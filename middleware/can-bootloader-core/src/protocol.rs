//! Command opcodes, response markers, and protocol limits.

// The first request byte selects a command; remaining bytes are its arguments.
pub const GET_INFO: u8 = 0xA1;
pub const GET_STATUS: u8 = 0xA2;
pub const START_UPDATE: u8 = 0xA3;
pub const WRITE_MEMORY: u8 = 0xA4;
pub const COMPUTE_CRC: u8 = 0xA5;
pub const ACTIVATE: u8 = 0xA6;
pub const START_APP: u8 = 0xA7;

// Responses prefix the command opcode with ACK or NACK.
pub const ACK: u8 = 0x5A;
pub const NACK: u8 = 0xB5;

// Version packs the major and minor numbers into the high and low nibbles.
pub const VERSION: u8 = 0x10;
// Keep this count consistent with the GET_INFO opcode list.
pub const COMMAND_COUNT: u8 = 7;

// Maximum host transfer block, in bytes.
pub const MAX_WRITE: usize = 256;

// Progress states sent in WRITE_MEMORY ACK responses.
pub const WRITE_READY: u8 = 0x01;
pub const WRITE_DONE: u8 = 0x03;

// Data frames the host may send per WRITE_READY; advertised in each WRITE_READY.
pub const WRITE_WINDOW: u8 = 8;

pub const WRITE_FRAME_PAYLOAD_SIZE: usize = 7;
pub const WRITE_BLOCK_FRAMES: usize = MAX_WRITE.div_ceil(WRITE_FRAME_PAYLOAD_SIZE);

const _: () = assert!(
    WRITE_WINDOW > 0 && WRITE_WINDOW as usize <= WRITE_BLOCK_FRAMES,
    "WRITE_WINDOW must be between 1 and the frames in one block"
);

// Failure reasons sent as the third byte of every NACK response.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum NackReason {
    NotStarted = 0x01,
    BadOffset = 0x02,
    OutOfRange = 0x03,
    FrameTooLong = 0x04,
    FlashFailed = 0x05,
    InvalidRequest = 0x06,
    EraseFailed = 0x07,
    ImageIncomplete = 0x08,
    CrcMismatch = 0x09,
    ReadFailed = 0x0A,
    NotVerified = 0x0B,
    ActivateFailed = 0x0C,
    NoValidApp = 0x0D,
    UnknownCommand = 0x0E,
}

// Bound hardware transmit draining when the bus is unavailable.
pub const TX_TIMEOUT_MS: u64 = 1000;
