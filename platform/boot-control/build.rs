use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let layout: &[u8] = match (
        env::var_os("CARGO_FEATURE_STM32H563ZI").is_some(),
        env::var_os("CARGO_FEATURE_STM32H523CE").is_some(),
    ) {
        (true, false) => include_bytes!("memory/stm32h563zi/memory.x"),
        (false, true) => include_bytes!("memory/stm32h523ce/memory.x"),
        _ => panic!("enable exactly one of the stm32h563zi or stm32h523ce features"),
    };
    let memory = out.join("memory.x");
    fs::write(&memory, layout).unwrap();
    println!("cargo::metadata=memory_x={}", memory.display());
    can_bootloader_config::generate_boot_request().unwrap_or_else(|error| panic!("{error}"));
    println!("cargo:rerun-if-changed=memory");
    println!("cargo:rerun-if-changed=build.rs");
}
