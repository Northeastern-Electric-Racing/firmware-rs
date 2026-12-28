use serde_json::Value;
use std::{env, error::Error, fs, path::PathBuf};

const ECUS_JSON: &str =
    include_str!("../../cangen/cangen-macro/Odyssey-Definitions/can-bootloader/ecus.json");

/// Check that `ecu` is listed for `mcu` in ecus.json, then generate its CAN IDs in OUT_DIR.
pub fn generate(mcu: &str, ecu: &str) -> Result<(), Box<dyn Error>> {
    let config: Value = serde_json::from_str(ECUS_JSON)?;
    validate_mcu(&config, mcu)?;
    let ecus = ecus_for_mcu(&config, mcu)?;
    let ecu = ecu.to_ascii_lowercase();
    if !ecus.contains(&ecu) {
        if let Some(other) = config["ecus"][ecu.as_str()]["mcu"].as_str() {
            return Err(format!("ECU {ecu:?} uses MCU {other}, not {mcu}").into());
        }
        return Err(format!(
            "Unknown ECU {ecu:?} for {mcu}; select one of: {}",
            ecus.join(", ")
        )
        .into());
    }
    let ecu = ecu.as_str();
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

/// Check that `mcu` is an MCU key in ecus.json.
fn validate_mcu(config: &Value, mcu: &str) -> Result<(), Box<dyn Error>> {
    let mcus = config["mcus"]
        .as_object()
        .ok_or("Missing mcus in ecus.json")?;
    if !mcus.contains_key(mcu) {
        let known: Vec<&str> = mcus.keys().map(String::as_str).collect();
        return Err(format!(
            "Unknown MCU {mcu:?}; ecus.json defines: {}",
            known.join(", ")
        )
        .into());
    }
    Ok(())
}

/// List the ECU names in ecus.json that use `mcu`.
fn ecus_for_mcu(config: &Value, mcu: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let ecus: Vec<String> = config["ecus"]
        .as_object()
        .ok_or("Missing ecus in ecus.json")?
        .iter()
        .filter(|(_, ecu)| ecu["mcu"].as_str() == Some(mcu))
        .map(|(name, _)| name.clone())
        .collect();
    if ecus.is_empty() {
        return Err(format!("No ECUs in ecus.json use MCU {mcu}").into());
    }
    Ok(ecus)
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

/// Write `contents` to `name` in OUT_DIR.
fn write_out(name: &str, contents: &str) -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("Missing OUT_DIR; call from build.rs")?);
    fs::write(out.join(name), contents)?;
    Ok(())
}
