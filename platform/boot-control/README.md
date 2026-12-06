# boot-control

Application-side support for the Atlas CAN bootloader. Boot-control confirms
application startup and handles CAN boot-entry requests. CAN initialization,
receive filters, and frame dispatch stay with the application.

## Application integration

Add `boot-control` as a workspace dependency:

```toml
# Workspace Cargo.toml
[workspace.dependencies]
boot-control = { git = "https://github.com/Northeastern-Electric-Racing/firmware-rs.git", branch = "develop", default-features = false, features = ["<chip>"] }
```

Replace `<chip>` with the application's chip feature from `boot-control`'s
`Cargo.toml`. The feature selects the memory layout, which must match the bootloader.

```toml
# Project Cargo.toml
[dependencies]
boot-control.workspace = true
```

Create a `boot-control` instance using the flash peripheral, confirm startup, and
pass it to the CAN task:

```rust
let mut bootloader = boot_control::Bootloader::new(p.FLASH);
// Confirm basic startup to prevent rollback on the next reset.
// Device initialization continues in application tasks.
bootloader
    .confirm_boot()
    .expect("Failed to confirm application startup");
can::start(spawner, can_resources, bootloader);
```

Calling `confirm_boot()` keeps the new firmware from being rolled back on the next
reset. Call it once the application's required startup checks have succeeded.

Add the ECU's boot-request ID to the CAN receive filter. In the receive task, use
the generated parser to identify the request, check its data, and enter the
bootloader:

```rust
match Msg::decode(&frame) {
    Some(Msg::<Ecu>BootRequest(_)) if boot_control::is_valid_request(frame.data()) => {
        // Application-specific cleanup before reset.
        bootloader.enter_bootloader();
    }
    _ => {}
}
```

Replace `<Ecu>BootRequest` with the cangen-generated boot-request message for the
application's ECU. Requests with invalid data are ignored. The valid request data comes
from `application_boot_request_data` in Odyssey-Definitions' `can-bootloader/ecus.json`.
`enter_bootloader()` saves the boot-entry request and resets.

## Memory layout

`boot-control` has a layout for each supported chip in `memory/<chip>/memory.x`,
selected by the chip feature. Each layout divides flash into these regions:

- `BOOTLOADER`: the bootloader.
- `FLASH`: the running application.
- `DFU`: new firmware staged by the bootloader until it is swapped into `FLASH`.
- `BOOTLOADER_STATE`: boot and update flags shared by the bootloader and the application.

Applications must link with the layout provided by `boot-control`, which matches the
bootloader. `boot-control` exports its `memory.x` path through Cargo build metadata as
`DEP_BOOT_CONTROL_MEMORY_X`. Copy it in the application's `build.rs`:

```rust
let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
let memory = env::var_os("DEP_BOOT_CONTROL_MEMORY_X")
    .expect("boot-control must provide the application memory layout");
fs::copy(memory, out.join("memory.x")).unwrap();
println!("cargo:rustc-link-search={}", out.display());
```
