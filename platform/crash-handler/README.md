# crash-handler

Panic and HardFault handling for the STM32H563 boards.

When a board panics (including `defmt::panic!`, `defmt::unwrap!` and the like) or hits a
HardFault, it saves a crash record in a part of RAM (`.uninit`) that the startup code doesn't
clear, then resets. On the next boot the record is logged over defmt and sent over CAN, so
crashes show up in the logs without a probe attached. The record survives a reset, but not a
power cycle.

The crate provides the `#[panic_handler]`, the `#[defmt::panic_handler]` and the `HardFault`
exception handler, so it replaces `panic-probe` and any `HardFault` a project defines itself.
It doesn't touch the shutdown pin or any other output.

## Adding it to a project

1. Add the dependency. In the h5-projects-rs workspace `Cargo.toml`:

   ```toml
   [workspace.dependencies]
   crash-handler = { git = "https://github.com/Northeastern-Electric-Racing/firmware-rs.git", branch = "develop" }
   ```

   In the project's `Cargo.toml`, also forward the `halt-on-crash` feature:

   ```toml
   [dependencies]
   crash-handler.workspace = true

   [features]
   halt-on-crash = ["crash-handler/halt-on-crash"]
   ```

   The crate selects the STM32H563ZI by default. On another chip, add `default-features = false`
   and select the chip through `boot-control`'s chip feature, as for `can-handler`.

2. Remove what the crate replaces. Leaving either one in fails the build.
   - `panic-probe` from `Cargo.toml` and `use panic_probe as _;` (a program can only have one
     `#[panic_handler]`).
   - The project's own `#[exception] unsafe fn HardFault` (duplicate `HardFault` symbol).

3. Give the board a crash report message in Odyssey-Definitions, with the same points as
   `Shepherd Crash Report` (`0x69C` in `bms.json`): `kind` u8, `count` u8, `line` u16,
   `detail` u32. Then write a function that packs a `CrashInfo` into it:

   ```rust,ignore
   use cangen::ToCanFrame;
   use embassy_stm32::can::Frame;

   pub fn crash_frame(crash: crash_handler::CrashInfo) -> Frame {
       cangen::ShepherdCrashReport::new()
           .with_kind(crash.kind())
           .with_count(crash.count())
           .with_line(crash.line())
           .with_detail(crash.detail())
           .to_can_frame()
   }
   ```

4. In `main()`, call `init()` right after `embassy_stm32::init`, before anything that could
   panic, and spawn `crash_report_task` with the project's outgoing CAN channel (the one given
   to `can_handler::can_tx`):

   ```rust,ignore
   let p = embassy_stm32::init(config);
   let last_crash = crash_handler::init();
   // ... set up CAN and spawn can_handler::can_tx ...
   spawner.spawn(
       crash_handler::crash_report_task(last_crash, can::OUTGOING.dyn_sender(), can::crash_frame)
           .expect("Failed to spawn crash_handler::crash_report_task()."),
   );
   ```

## What gets sent

If the previous boot crashed, the frame is sent 3 times, 1 s apart, because CAN automatic
retransmit is off.

| Field    | Meaning |
|----------|---------|
| `kind`   | `1` HardFault, `2` panic, `3` defmt panic |
| `count`  | Crashes since the board last ran for 10 s without crashing, capped at 255. Goes up during a boot loop. |
| `line`   | Source line of a panic. `0` for a HardFault or a defmt panic, since defmt doesn't pass on the location. |
| `detail` | The PC for a HardFault, or an FNV-1a hash of the panic's source file path. `0` for a defmt panic. |

The record is marked as reported instead of erased, so `count` keeps going if the board
crashes again before it has run for 10 s.

## Bench debugging

- **With a probe attached** (`cargo run`, `cargo embed`), a panic still ends in a HardFault, so
  probe-rs halts and prints a backtrace like it did with `panic-probe`.
- **`halt-on-crash`** makes a crash hang instead of reset, so you can attach a debugger to a
  board that crashed on its own. The hang pets the watchdog, and the watchdog is frozen while a
  debugger has the core halted. Attach with `probe-rs attach --chip STM32H563ZITx <elf>`;
  `cargo run` and `cargo embed` reset the chip when they connect. Never build the car firmware
  with this feature.

## Decoding a crash report

`scripts/decode_crash.py` maps a crash report back to the source:

```text
# panic: finds the file by hashing every <project>/src/**/*.rs path
python3 scripts/decode_crash.py 02 01 00 2a 1c 3e 5f 7a --repo ../h5-projects-rs --project shepherd-3

# HardFault: needs the exact ELF that was running, to look up the PC
python3 scripts/decode_crash.py 01 01 00 00 08 01 23 45 --elf target/thumbv8m.main-none-eabihf/release/shepherd-3

# already-decoded fields (e.g. from Calypso): kind count line detail
python3 scripts/decode_crash.py --fields 2 1 42 0x1c3e5f7a --repo ../h5-projects-rs
```

Without `--project`, every project in the repo is searched. A panic inside a dependency
(can-handler, embassy, ...) is compiled from an absolute path on the machine that built it,
so it only matches with `--extra-dir <that dependency's source folder>` on that machine.

The PC lookup uses `addr2line` if it's installed (`cargo install addr2line --features bin`),
which shows the full inlined call chain. Otherwise it falls back to `llvm-objdump` from the
toolchain's `llvm-tools`, which only shows the function containing the PC and the innermost line.

## Limitations

- defmt panics don't record a location. With a probe attached, the defmt log has it.
- Watchdog resets aren't recorded as crashes. `init()` logs the reset cause over defmt only.
- A power cycle loses the record.
