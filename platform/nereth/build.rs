use std::{env, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-changed=proto");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    // Replaces protoc: compile the .proto in pure Rust (same as -Iproto)
    let fds = protox::Compiler::new(["proto"])
        .unwrap()
        .include_imports(true)
        .open_files(["serverdata.proto"])
        .unwrap()
        .encode_file_descriptor_set();

    let fds_path = out_dir.join("serverdata.fds");
    std::fs::write(&fds_path, fds).unwrap();

    let mut generator = micropb_gen::Generator::new();
    generator
        .use_container_heapless()
        .configure(
            ".serverdata.v2.ServerData.values",
            micropb_gen::Config::new().max_len(4),
        )
        .configure(
            ".serverdata.v2.ServerData.unit",
            micropb_gen::Config::new().max_bytes(18),
        );

    generator
        .compile_fdset_file(&fds_path, out_dir.join("serverdata.rs"))
        .unwrap();

    // ConfigurationData
    let config_fds = protox::Compiler::new(["proto"])
        .unwrap()
        .include_imports(true)
        .open_files(["configdata.proto"])
        .unwrap()
        .encode_file_descriptor_set();

    let config_fds_path = out_dir.join("configdata.fds");
    std::fs::write(&config_fds_path, config_fds).unwrap();

    let mut config_gen = micropb_gen::Generator::new();
    config_gen.use_container_heapless();

    config_gen
        .compile_fdset_file(&config_fds_path, out_dir.join("configdata.rs"))
        .unwrap();

    // ConfigurationData
    let configschema_fds = protox::Compiler::new(["proto"])
        .unwrap()
        .include_imports(true)
        .open_files(["configschema.proto"])
        .unwrap()
        .encode_file_descriptor_set();

    let configschema_fds_path = out_dir.join("configschema.fds");
    std::fs::write(&configschema_fds_path, configschema_fds).unwrap();

    let mut configschema_gen = micropb_gen::Generator::new();
    configschema_gen.use_container_heapless();

    let mut configschema_gen = micropb_gen::Generator::new();
    configschema_gen
        .use_container_heapless()
        .configure(
            ".configschema.v1.ConfigurationSchema.items",
            micropb_gen::Config::new().max_len(32),
        )
        .configure(
            ".configschema.v1.ConfigurationSchema.node_name",
            micropb_gen::Config::new().max_bytes(16),
        )
        .configure(
            ".configschema.v1.ConfigurationSchemaItem.key",
            micropb_gen::Config::new().max_bytes(64),
        );

    configschema_gen
        .compile_fdset_file(&configschema_fds_path, out_dir.join("configschema.rs"))
        .unwrap();
}
