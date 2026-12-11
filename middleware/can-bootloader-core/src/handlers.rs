//! Implement host commands, packet acknowledgements, and staged-image activation.

use embassy_boot::BlockingFirmwareUpdater;
use embedded_storage::nor_flash::NorFlash;

use crate::flash;
use crate::image::{self, active_size};
use crate::link::Link;
use crate::protocol::*;
use crate::transport::{Frame, Transport};
use crate::types::{BootAction, Context, UpdateState};

// Request lengths include the opcode byte.
const WRITE_REQUEST_LEN: usize = 7;
const START_UPDATE_LEN: usize = 8;

// A WRITE_MEMORY block's DFU offset and byte count.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Block {
    offset: u32,
    count: u32,
}

// A block still receiving data frames.
struct PendingWrite {
    block: Block,
    buffer: [u8; MAX_WRITE], // Stage the whole block before touching flash.
    received: usize,
    next_sequence: u8,
    // Set once a gap is reported, so later out-of-order frames stay silent.
    gap_reported: bool,
}

/// Keep retry bookkeeping across commands within one bootloader session.
pub struct Handlers {
    // Remember the last committed block so a lost final ACK does not cause a rewrite.
    completed: Option<Block>,
    // Kept across requests so a repeated request resumes the block.
    pending: Option<PendingWrite>,
}

impl Handlers {
    /// Start with no completed block available for duplicate detection.
    pub const fn new() -> Self {
        Self {
            completed: None,
            pending: None,
        }
    }

    /// ACK the ping, then advertise the version and supported command opcodes.
    pub async fn get_info<T: Transport>(&mut self, link: &mut Link<'_, T>) {
        // Split the capability list across two classical CAN frames.
        let first = [
            GET_INFO,
            VERSION,
            COMMAND_COUNT,
            GET_INFO,
            GET_STATUS,
            START_UPDATE,
            WRITE_MEMORY,
            COMPUTE_CRC,
        ];
        let second = [GET_INFO, ACTIVATE, START_APP];

        if link.ack(GET_INFO).await {
            let _ = link.send(&first).await;
            let _ = link.send(&second).await;
        }
    }

    /// Return version and session state using the existing GET_STATUS wire format.
    pub async fn get_status<T: Transport>(&mut self, link: &mut Link<'_, T>, context: &Context) {
        let response = [GET_STATUS, VERSION, context.state.code()];
        if link.ack(GET_STATUS).await {
            let _ = link.send(&response).await;
        }
    }

    /// Accept image metadata and erase the DFU sectors before any blocks are written.
    pub async fn start_update<T, DFU, STATE>(
        &mut self,
        frame: &Frame,
        link: &mut Link<'_, T>,
        updater: &mut BlockingFirmwareUpdater<'_, DFU, STATE>,
        context: &mut Context,
    ) where
        T: Transport,
        DFU: NorFlash,
        STATE: NorFlash,
    {
        let data = frame.data();
        if data.len() != START_UPDATE_LEN {
            let _ = link.nack(START_UPDATE, NackReason::InvalidRequest).await;
            return;
        }

        // Payload: opcode, 24-bit image length, then 32-bit CRC, all big-endian.
        let image_size = u24(&data[1..4]);
        let expected_crc = u32be(&data[4..8]);

        if image_size == 0 || image_size > active_size() {
            let _ = link.nack(START_UPDATE, NackReason::OutOfRange).await;
            return;
        }

        self.completed = None;
        self.pending = None;

        // A failed erase leaves no transfer to write into.
        if !flash::erase(updater, image_size) {
            *context = Context::new();
            let _ = link.nack(START_UPDATE, NackReason::EraseFailed).await;
            return;
        }

        context.start(image_size, expected_crc); // A new transfer invalidates verification.
        let _ = link.ack(START_UPDATE).await;
    }

    /// Start or resume a block, or confirm one that is already written.
    pub async fn write_memory<T: Transport>(
        &mut self,
        frame: &Frame,
        link: &mut Link<'_, T>,
        context: &Context,
        write_size: u32,
    ) {
        let data = frame.data();
        if data.len() != WRITE_REQUEST_LEN {
            let _ = link.nack(WRITE_MEMORY, NackReason::InvalidRequest).await;
            return;
        }
        if context.state == UpdateState::Idle {
            let _ = link.nack(WRITE_MEMORY, NackReason::NotStarted).await;
            return;
        }

        // Payload: opcode, 32-bit DFU offset, then 16-bit byte count.
        let block = Block {
            offset: u32be(&data[1..5]),
            count: u16be(&data[5..7]) as u32,
        };

        // A repeated completed request needs an ACK, not another flash write.
        if self.completed == Some(block) {
            let _ = link.write_done().await;
            return;
        }

        // A repeated pending request resumes from the next missing frame.
        if let Some(pending) = &mut self.pending
            && pending.block == block
        {
            pending.gap_reported = false;
            let _ = link.write_ready(pending.next_sequence).await;
            return;
        }

        if let Err(reason) = check_write(context, block.offset, block.count, write_size) {
            let _ = link.nack(WRITE_MEMORY, reason).await;
            return;
        }

        self.completed = None; // Retain retry state for only one block.
        // Sequence numbers restart at zero for each block.
        self.pending = Some(PendingWrite {
            block,
            buffer: [0; MAX_WRITE],
            received: 0,
            next_sequence: 0,
            gap_reported: false,
        });
        let _ = link.write_ready(0).await;
    }

    /// Store the next frame of the pending block, then commit the block once complete.
    pub async fn write_data<T, DFU, STATE>(
        &mut self,
        frame: &Frame,
        link: &mut Link<'_, T>,
        updater: &mut BlockingFirmwareUpdater<'_, DFU, STATE>,
        context: &mut Context,
    ) where
        T: Transport,
        DFU: NorFlash,
        STATE: NorFlash,
    {
        let Some(pending) = &mut self.pending else {
            return;
        };

        // Data frames carry one sequence byte and up to seven image bytes.
        let Some((&sequence, bytes)) = frame.data().split_first() else {
            return;
        };

        // Report the first frame after a gap so the host resends from the missing one.
        if bytes.is_empty() || sequence != pending.next_sequence {
            if !pending.gap_reported {
                pending.gap_reported = true;
                let _ = link.write_ready(pending.next_sequence).await;
            }
            return;
        }
        pending.gap_reported = false;

        let count = pending.block.count as usize;
        if bytes.len() > count - pending.received {
            // Reject packets past this block.
            self.pending = None;
            let _ = link.nack(WRITE_MEMORY, NackReason::FrameTooLong).await;
            return;
        }

        pending.buffer[pending.received..pending.received + bytes.len()].copy_from_slice(bytes);
        pending.received += bytes.len();
        pending.next_sequence = pending.next_sequence.wrapping_add(1);

        if pending.received < count {
            // Each full window gets one Ready so the host can send the next window.
            if pending.next_sequence % WRITE_WINDOW == 0 {
                let _ = link.write_ready(pending.next_sequence).await;
            }
            return;
        }

        // The last window gets Written instead, once the block is in flash.
        let block = pending.block;
        let written = flash::write(updater, block.offset, &pending.buffer[..count]);
        self.pending = None;
        if !written {
            let _ = link.nack(WRITE_MEMORY, NackReason::FlashFailed).await;
            return;
        }

        context.next_offset += block.count; // Advance only after the flash write succeeds.
        context.state = UpdateState::Updating;
        self.completed = Some(block);
        let _ = link.write_done().await;
    }

    /// Verify the complete staged image before allowing activation.
    pub async fn compute_crc<T, DFU, STATE>(
        &mut self,
        link: &mut Link<'_, T>,
        updater: &mut BlockingFirmwareUpdater<'_, DFU, STATE>,
        context: &mut Context,
    ) where
        T: Transport,
        DFU: NorFlash,
        STATE: NorFlash,
    {
        // A CRC request cannot verify an unannounced or partially received image.
        if context.state == UpdateState::Idle {
            let _ = link.nack(COMPUTE_CRC, NackReason::NotStarted).await;
            return;
        }
        if context.next_offset != context.image_size {
            let _ = link.nack(COMPUTE_CRC, NackReason::ImageIncomplete).await;
            return;
        }

        let Some(value) = flash::crc(updater, context.image_size) else {
            let _ = link.nack(COMPUTE_CRC, NackReason::ReadFailed).await;
            return;
        };

        if value != context.expected_crc || !flash::image_valid(updater) {
            context.state = UpdateState::Updating; // Revoke any earlier verification.
            let _ = link.nack(COMPUTE_CRC, NackReason::CrcMismatch).await;
            return;
        }

        context.state = UpdateState::Verified; // ACTIVATE is permitted from this point.
        let bytes = value.to_be_bytes();
        let response = [COMPUTE_CRC, bytes[0], bytes[1], bytes[2], bytes[3]];

        if link.ack(COMPUTE_CRC).await {
            let _ = link.send(&response).await;
        }
    }

    /// Persist the swap request and reset only after transmitting the ACK.
    pub async fn activate<T, DFU, STATE>(
        &mut self,
        link: &mut Link<'_, T>,
        updater: &mut BlockingFirmwareUpdater<'_, DFU, STATE>,
        context: &Context,
    ) -> Option<BootAction>
    where
        T: Transport,
        DFU: NorFlash,
        STATE: NorFlash,
    {
        if context.state != UpdateState::Verified {
            let _ = link.nack(ACTIVATE, NackReason::NotVerified).await;
            return None;
        }

        // BootLoader::prepare performs the swap on the next boot.
        if updater.mark_updated().is_err() {
            let _ = link.nack(ACTIVATE, NackReason::ActivateFailed).await;
            return None;
        }

        // Resetting while the ACK is queued would leave the host unsure of success.
        if link.ack(ACTIVATE).await && link.flush().await {
            Some(BootAction::Reset)
        } else {
            None
        }
    }

    /// ACK and launch the current active image without activating staged firmware.
    pub async fn start_app<T: Transport>(&mut self, link: &mut Link<'_, T>) -> Option<BootAction> {
        if !image::active_valid() {
            let _ = link.nack(START_APP, NackReason::NoValidApp).await;
            return None;
        }

        if link.ack(START_APP).await && link.flush().await {
            Some(BootAction::StartApp)
        } else {
            None
        }
    }
}

// Accept sequential, bounded blocks with aligned starts and final-block padding.
// A rejected block returns its NACK reason.
fn check_write(
    context: &Context,
    offset: u32,
    count: u32,
    write_size: u32,
) -> Result<(), NackReason> {
    // Disallow holes and rewrites; the duplicate-block path handles lost ACKs.
    if offset != context.next_offset {
        return Err(NackReason::BadOffset);
    }

    if count == 0
        || count as usize > MAX_WRITE
        || !offset.is_multiple_of(write_size)
        || offset + count > context.image_size
    {
        return Err(NackReason::OutOfRange);
    }

    // Only the final block may need padding to the flash write size.
    if offset + count == context.image_size || count.is_multiple_of(write_size) {
        Ok(())
    } else {
        Err(NackReason::OutOfRange)
    }
}

// Callers validate request lengths before decoding these big-endian fields.
fn u32be(data: &[u8]) -> u32 {
    ((data[0] as u32) << 24) | ((data[1] as u32) << 16) | ((data[2] as u32) << 8) | data[3] as u32
}

fn u24(data: &[u8]) -> u32 {
    ((data[0] as u32) << 16) | ((data[1] as u32) << 8) | data[2] as u32
}

fn u16be(data: &[u8]) -> u16 {
    ((data[0] as u16) << 8) | data[1] as u16
}
