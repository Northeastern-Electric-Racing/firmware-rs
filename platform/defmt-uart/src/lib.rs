//! defmt global logger that writes the encoded frame stream to a blocking byte writer (usually a
//! UART) instead of RTT.
//!
//! Chip-agnostic: [`init`] takes any [`embedded_io::Write`] (for example embassy-stm32's blocking
//! `UartTx`) with a `'static` lifetime, so this crate has no HAL or chip dependency.
//!
//! Typical use is running firmware in an emulator such as Renode, which cannot read RTT but does
//! model UARTs. The output is defmt's binary (rzCOBS-encoded) frame stream, not text; decode it
//! with `defmt-print -e <elf>`.
//!
//! Behaviour:
//! - Frames logged before [`init`] are dropped.
//! - Every frame is written inside a critical section, so frames from interrupts and thread mode
//!   never interleave. Writing is blocking, so logging costs as long as the bytes take to send.
//! - Logging from inside the logger (e.g. a panic while a frame is open) panics with
//!   "defmt logger taken reentrantly", like defmt-rtt.
//! - Write errors are ignored: there is nowhere to report them.
//!
//! The crate provides `#[defmt::global_logger]`, so it cannot be linked together with
//! `defmt-rtt` or any other global logger.

#![no_std]

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

/// Object-safe view of a blocking writer, so writers of any type (and any error type) can be
/// stored in one `static`.
trait Sink {
    fn write_all(&mut self, bytes: &[u8]);
    fn flush(&mut self);
}

impl<W: embedded_io::Write> Sink for W {
    fn write_all(&mut self, bytes: &[u8]) {
        let _ = embedded_io::Write::write_all(self, bytes);
    }

    fn flush(&mut self) {
        let _ = embedded_io::Write::flush(self);
    }
}

/// `static` storage that is only touched while holding the logger's critical section.
struct CsCell<T>(UnsafeCell<T>);

// SAFETY: every access happens inside the critical section taken in `acquire`
// (or in `init`, which takes its own critical section).
unsafe impl<T> Sync for CsCell<T> {}

impl<T> CsCell<T> {
    const fn new(value: T) -> Self {
        Self(UnsafeCell::new(value))
    }

    /// # Safety
    /// Caller must hold the critical section and not create overlapping references.
    #[allow(clippy::mut_from_ref)]
    unsafe fn get(&self) -> &mut T {
        unsafe { &mut *self.0.get() }
    }
}

static SINK: CsCell<Option<&'static mut dyn Sink>> = CsCell::new(None);
static ENCODER: CsCell<defmt::Encoder> = CsCell::new(defmt::Encoder::new());
static CS_RESTORE: CsCell<critical_section::RestoreState> =
    CsCell::new(critical_section::RestoreState::invalid());
static TAKEN: AtomicBool = AtomicBool::new(false);

/// Starts sending defmt output to `writer`. Call as early as possible; frames logged before this
/// are dropped. Calling it again replaces the writer.
///
/// `writer` must be `'static`; put it in a `static_cell::StaticCell`:
///
/// ```ignore
/// static UART: StaticCell<UartTx<'static, Blocking>> = StaticCell::new();
/// let tx = UartTx::new_blocking(p.USART1, p.PA9, Config::default()).unwrap();
/// defmt_uart::init(UART.init(tx));
/// ```
pub fn init<W: embedded_io::Write + 'static>(writer: &'static mut W) {
    critical_section::with(|_| {
        // SAFETY: inside a critical section, and no frame can be in progress because `acquire`
        // also holds the critical section for a whole frame.
        unsafe { *SINK.get() = Some(writer) };
    });
}

fn write_to_sink(bytes: &[u8]) {
    // SAFETY: only called from the logger callbacks, which run inside the critical section
    // taken in `acquire`.
    if let Some(sink) = unsafe { SINK.get() } {
        sink.write_all(bytes);
    }
}

#[defmt::global_logger]
struct UartLogger;

unsafe impl defmt::Logger for UartLogger {
    fn acquire() {
        // SAFETY: released in `release`, which defmt always calls after `acquire`.
        let restore = unsafe { critical_section::acquire() };

        if TAKEN.load(Ordering::Relaxed) {
            panic!("defmt logger taken reentrantly");
        }
        TAKEN.store(true, Ordering::Relaxed);

        // SAFETY: we hold the critical section.
        unsafe {
            *CS_RESTORE.get() = restore;
            ENCODER.get().start_frame(write_to_sink);
        }
    }

    unsafe fn flush() {
        // SAFETY: defmt only calls this between `acquire` and `release`.
        if let Some(sink) = unsafe { SINK.get() } {
            sink.flush();
        }
    }

    unsafe fn release() {
        // SAFETY: defmt only calls this after `acquire`, so we hold the critical section.
        unsafe {
            ENCODER.get().end_frame(write_to_sink);
            TAKEN.store(false, Ordering::Relaxed);
            critical_section::release(*CS_RESTORE.get());
        }
    }

    unsafe fn write(bytes: &[u8]) {
        // SAFETY: defmt only calls this between `acquire` and `release`.
        unsafe { ENCODER.get().write(bytes, write_to_sink) };
    }
}
