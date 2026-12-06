use serde_json::Value;
use std::{env, error::Error, fs, path::PathBuf};

const ECUS_JSON: &str =
    include_str!("../../cangen/cangen-macro/Odyssey-Definitions/can-bootloader/ecus.json");

/// Generate typed CAN IDs for the selected ECU in OUT_DIR.
pub fn generate(ecu: &str) -> Result<(), Box<dyn Error>> {
    let config: Value = serde_json::from_str(ECUS_JSON)?;
    let can = config["ecus"][ecu]["can"]
        .as_object()
        .ok_or_else(|| format!("Missing CAN configuration for {ecu} in ecus.json"))?;
    let mut output = String::new();
    for (field, constant) in [
        ("request_id", "REQUEST_ID"),
        ("response_id", "RESPONSE_ID"),
        ("write_data_id", "DATA_ID"),
    ] {
        let value = can
            .get(field)
            .ok_or_else(|| format!("Missing {ecu}.{field}"))?;
        let id = unsigned(&value["id"])
            .and_then(|id| u32::try_from(id).ok())
            .ok_or_else(|| format!("Invalid {ecu}.{field}.id"))?;
        let extended = value["is_ext"]
            .as_bool()
            .ok_or_else(|| format!("Invalid {ecu}.{field}.is_ext"))?;
        let (kind, id_type) = if extended {
            ("Extended", "ExtendedId")
        } else {
            ("Standard", "StandardId")
        };
        output.push_str(&format!(
            "pub const {constant}: embedded_can::Id = match embedded_can::{id_type}::new({id}) {{ Some(id) => embedded_can::Id::{kind}(id), None => panic!(\"Invalid CAN ID\") }};\n"
        ));
    }
    write_out("ecu_can.rs", &output)
}

/// Generate the application boot request data in OUT_DIR.
pub fn generate_boot_request() -> Result<(), Box<dyn Error>> {
    let config: Value = serde_json::from_str(ECUS_JSON)?;
    let data = config["application_boot_request_data"]
        .as_array()
        .ok_or("Missing application_boot_request_data in ecus.json")?
        .iter()
        .map(|byte| unsigned(byte).and_then(|byte| u8::try_from(byte).ok()))
        .collect::<Option<Vec<u8>>>()
        .ok_or("Invalid application_boot_request_data in ecus.json")?;
    let bytes: Vec<String> = data.iter().map(|byte| format!("{byte:#04x}")).collect();
    write_out(
        "boot_request.rs",
        &format!(
            "const BOOT_REQUEST_DATA: &[u8] = &[{}];\n",
            bytes.join(", ")
        ),
    )
}

/// Decimal JSON numbers or quoted hexadecimal values with a 0x prefix.
fn unsigned(value: &Value) -> Option<u64> {
    match value {
        Value::String(text) => text
            .strip_prefix("0x")
            .or_else(|| text.strip_prefix("0X"))
            .filter(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(|digits| u64::from_str_radix(digits, 16).ok()),
        value => value.as_u64(),
    }
}

fn write_out(name: &str, contents: &str) -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("Missing OUT_DIR; call from build.rs")?);
    fs::write(out.join(name), contents)?;
    Ok(())
}
