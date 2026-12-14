# defmt-uart

A defmt global logger that sends the encoded frame stream to any blocking
[`embedded_io::Write`](https://docs.rs/embedded-io) writer, usually a UART, instead of RTT.

It was written for running firmware in [Renode](https://renode.io), which can't read RTT but
does model UARTs. It works on real hardware too, as long as the receiver decodes defmt frames.

The crate is chip-agnostic. It depends only on `defmt`, `critical-section` and `embedded-io`,
so the caller creates the UART, for example embassy-stm32's blocking `UartTx`.

## Use

```toml
# Cargo.toml (make it optional if only some builds should use it)
defmt-uart = { git = "https://github.com/Northeastern-Electric-Racing/firmware-rs.git", branch = "develop", optional = true }
```

```rust
// Replace `use defmt_rtt as _;`. Only one defmt global logger can be linked.
#[cfg(not(feature = "renode"))]
use defmt_rtt as _;

let p = embassy_stm32::init(config);

#[cfg(feature = "renode")]
{
    use embassy_stm32::{mode::Blocking, usart::{Config, UartTx}};
    use static_cell::StaticCell;

    static LOG_UART: StaticCell<UartTx<'static, Blocking>> = StaticCell::new();
    let mut config = Config::default();
    config.baudrate = 115_200;
    if let Ok(tx) = UartTx::new_blocking(p.USART1, p.PA9, config) {
        defmt_uart::init(LOG_UART.init(tx));
    }
}
```

Read the logs (Renode serving the UART on a TCP port):

```bash
nc localhost 3456 | defmt-print -e target/thumbv8m.main-none-eabihf/release/<binary>
```

## Behaviour

- Frames logged before `init` are dropped. Calling `init` again replaces the writer.
- Each frame is written inside a critical section, so frames never interleave. Writes block, so
  a frame takes as long as its bytes take to send at the UART's baud rate.
- Logging from inside the logger panics with `defmt logger taken reentrantly`, like defmt-rtt.
- Write errors are ignored.
- The project needs a `critical-section` implementation, for example cortex-m's
  `critical-section-single-core` feature.
