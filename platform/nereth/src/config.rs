#![allow(dead_code)]

use crate::ZenohConfig;
use crate::config::configdata::configdata_::v1_::ConfigData_::Values;
use crate::config::configschema::configschema_::v1_::ConfigurationSchemaItem_::DefaultValue;
use crate::config::configschema::configschema_::v1_::{
    ConfigurationSchema, ConfigurationSchemaItem,
};
use atomic_float::AtomicF32;
use core::str::from_utf8;
use core::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use core::time::Duration;
use embassy_futures::join::join;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::channel::Channel;
use micropb::{MessageDecode, MessageEncode, PbDecoder, PbEncoder};
use phf::phf_map;
use static_cell::StaticCell;
use zenoh_nostd::session::zenoh::{error, info, keyexpr};
use zenoh_nostd::session::*;

#[allow(
    clippy::all,
    non_camel_case_types,
    non_snake_case,
    unused_imports,
    unused_variables,
    unused_parens
)]
mod configdata {
    include!(concat!(env!("OUT_DIR"), "/configdata.rs"));
}

#[allow(
    clippy::all,
    non_camel_case_types,
    non_snake_case,
    unused_imports,
    unused_variables,
    unused_parens
)]
mod configschema {
    include!(concat!(env!("OUT_DIR"), "/configschema.rs"));
}

pub type ConfigData = configdata::configdata_::v1_::ConfigData;

/// Max size of one board's encoded schema
const MAX_SCHEMA_BYTES: usize = 2560;

/// VCU params
pub mod vcu {
    use super::*;

    pub static INT: IntData = IntData::new(0);
    pub static FLOAT: FloatData = FloatData::new(0.0);
    pub static BOOL: BoolData = BoolData::new(true);

    pub(super) const NAME: &str = "VCU";
    pub(super) const SCHEMA_KEY: &str = "NER_CONF/SCHEMA/VCU";
    pub(super) const PREFIX: &str = "NER_CONF/SEND/VCU/*";
    pub(super) static PARAMS: phf::Map<&'static str, Param> = phf_map! {
        "NER_CONF/SEND/VCU/vcu_int" => Param::Int(&INT),
        "NER_CONF/SEND/VCU/vcu_float" => Param::Float(&FLOAT),
        "NER_CONF/SEND/VCU/vcu_bool" => Param::Bool(&BOOL),
    };
}

/// MSB1 params
pub mod msb1 {
    use super::*;

    pub static INT: IntData = IntData::new(0);
    pub static FLOAT: FloatData = FloatData::new(0.0);
    pub static BOOL: BoolData = BoolData::new(true);

    pub(super) const NAME: &str = "MSB1";
    pub(super) const SCHEMA_KEY: &str = "NER_CONF/SCHEMA/MSB1";
    pub(super) const PREFIX: &str = "NER_CONF/SEND/MSB1/*";
    pub(super) static PARAMS: phf::Map<&'static str, Param> = phf_map! {
        "NER_CONF/SEND/MSB1/msb1_int" => Param::Int(&INT),
        "NER_CONF/SEND/MSB1/msb1_float" => Param::Float(&FLOAT),
        "NER_CONF/SEND/MSB1/msb1_bool" => Param::Bool(&BOOL),
    };
}

/// MSB2 params
pub mod msb2 {
    use super::*;

    pub static INT: IntData = IntData::new(0);
    pub static FLOAT: FloatData = FloatData::new(0.0);
    pub static BOOL: BoolData = BoolData::new(true);

    pub(super) const NAME: &str = "MSB2";
    pub(super) const SCHEMA_KEY: &str = "NER_CONF/SCHEMA/MSB2";
    pub(super) const PREFIX: &str = "NER_CONF/SEND/MSB2/*";
    pub(super) static PARAMS: phf::Map<&'static str, Param> = phf_map! {
        "NER_CONF/SEND/MSB2/msb2_int" => Param::Int(&INT),
        "NER_CONF/SEND/MSB2/msb2_float" => Param::Float(&FLOAT),
        "NER_CONF/SEND/MSB2/msb2_bool" => Param::Bool(&BOOL),
    };
}

/// Compute params
pub mod compute {
    use super::*;

    pub static INT: IntData = IntData::new(0);
    pub static FLOAT: FloatData = FloatData::new(0.0);
    pub static BOOL: BoolData = BoolData::new(true);

    pub(super) const NAME: &str = "COMPUTE";
    pub(super) const SCHEMA_KEY: &str = "NER_CONF/SCHEMA/COMPUTE";
    pub(super) const PREFIX: &str = "NER_CONF/SEND/COMPUTE/*";
    pub(super) static PARAMS: phf::Map<&'static str, Param> = phf_map! {
        "NER_CONF/SEND/COMPUTE/compute_int" => Param::Int(&INT),
        "NER_CONF/SEND/COMPUTE/compute_float" => Param::Float(&FLOAT),
        "NER_CONF/SEND/COMPUTE/compute_bool" => Param::Bool(&BOOL),
    };
}

/// Typed handle to a param static
enum Param {
    Int(&'static IntData),
    Float(&'static FloatData),
    Bool(&'static BoolData),
}
impl Param {
    /// Store the decoded value, returns false if its type doesn't match this param
    fn update(&self, value: &Values) -> bool {
        match (self, value) {
            (Param::Int(p), Values::ValueI(v)) => {
                p.set(*v);
                true
            }
            (Param::Float(p), Values::ValueF(v)) => {
                p.set(*v);
                true
            }
            (Param::Bool(p), Values::ValueB(v)) => {
                p.set(*v);
                true
            }
            _ => false,
        }
    }

    /// The compile-time default, typed for the schema
    fn default_value(&self) -> DefaultValue {
        match self {
            Param::Int(p) => DefaultValue::ValueI(p.default),
            Param::Float(p) => DefaultValue::ValueF(p.default),
            Param::Bool(p) => DefaultValue::ValueB(p.default),
        }
    }
}

pub struct IntData {
    value: AtomicI32,
    default: i32,
}
impl IntData {
    const fn new(default: i32) -> Self {
        Self {
            value: AtomicI32::new(default),
            default,
        }
    }
    pub fn get(&self) -> i32 {
        self.value.load(Ordering::Relaxed)
    }
    fn set(&self, v: i32) {
        self.value.store(v, Ordering::Relaxed);
    }
}

pub struct FloatData {
    value: AtomicF32,
    default: f32,
}
impl FloatData {
    const fn new(default: f32) -> Self {
        Self {
            value: AtomicF32::new(default),
            default,
        }
    }
    pub fn get(&self) -> f32 {
        self.value.load(Ordering::Relaxed)
    }
    fn set(&self, v: f32) {
        self.value.store(v, Ordering::Relaxed);
    }
}

pub struct BoolData {
    value: AtomicBool,
    default: bool,
}
impl BoolData {
    const fn new(default: bool) -> Self {
        Self {
            value: AtomicBool::new(default),
            default,
        }
    }
    pub fn get(&self) -> bool {
        self.value.load(Ordering::Relaxed)
    }
    fn set(&self, v: bool) {
        self.value.store(v, Ordering::Relaxed);
    }
}

/// Build this board's ConfigurationSchema from its phf map and encode it once.
/// Returns the encoded bytes, kept for the publish and every queryable reply.
fn build_schema(
    id: u8,
    name: &str,
    params: &'static phf::Map<&'static str, Param>,
) -> Option<&'static [u8]> {
    let mut node_name = heapless::String::new();
    if node_name.push_str(name).is_err() {
        error!("[Config] Node name '{}' too long for schema", name);
        return None;
    }
    let mut schema = ConfigurationSchema {
        node_id: id as u32,
        node_name,
        ..Default::default()
    };

    for (key, param) in params.entries() {
        let mut item = ConfigurationSchemaItem::default();
        if item.key.push_str(key).is_err() {
            error!("[Config] Key '{}' too long for schema", key);
            return None;
        }
        item.default_value = Some(param.default_value());
        if schema.items.push(item).is_err() {
            error!("[Config] Too many params for schema on {}", name);
            return None;
        }
    }

    let mut encoder = PbEncoder::new(heapless::Vec::<u8, MAX_SCHEMA_BYTES>::new());
    if schema.encode(&mut encoder).is_err() {
        error!("[Config] Schema for {} too big to encode", name);
        return None;
    }

    static SCHEMA_BYTES: StaticCell<heapless::Vec<u8, MAX_SCHEMA_BYTES>> = StaticCell::new();
    Some(SCHEMA_BYTES.init(encoder.into_writer()).as_slice())
}

/// Route a key and protobuf payload from zenoh to the matching param
fn handle_update(key: &str, payload: &[u8], params: &'static phf::Map<&'static str, Param>) {
    // Look up first so unknown keys skip the decode
    let Some(param) = params.get(key) else {
        info!("[Config] Ignoring unknown key '{}'", key);
        return;
    };

    let mut msg = ConfigData::default();
    let mut decoder = PbDecoder::new(payload);
    if msg.decode(&mut decoder, payload.len()).is_err() {
        error!("[Config] Couldn't decode ConfigData for '{}'", key);
        return;
    }

    match &msg.values {
        Some(v) => {
            if !param.update(v) {
                error!("[Config] Wrong value type sent for '{}'", key);
            }
        }
        None => error!("[Config] No value set for '{}'", key),
    }
}

/// Callback for the startup query
fn on_query_reply(resp: &GetResponse<'_>, params: &'static phf::Map<&'static str, Param>) {
    match resp {
        GetResponse::Ok(reply) => handle_update(reply.keyexpr().as_str(), reply.payload(), params),
        GetResponse::Err(reply) => error!(
            "[Config] Query error from '{}': {:?}",
            reply.keyexpr().as_str(),
            from_utf8(reply.payload())
        ),
    }
}

/// Queries every param once, then keeps them updated from a subscriber
#[embassy_executor::task]
pub async fn config_task(session: &'static Session<'static, ZenohConfig>, id: u8) {
    // Match board to its module's name, keys and phf map
    let (name, schema_key, prefix, params) = match id {
        0 => (vcu::NAME, vcu::SCHEMA_KEY, vcu::PREFIX, &vcu::PARAMS),
        1 => (msb1::NAME, msb1::SCHEMA_KEY, msb1::PREFIX, &msb1::PARAMS),
        2 => (msb2::NAME, msb2::SCHEMA_KEY, msb2::PREFIX, &msb2::PARAMS),
        3 => (
            compute::NAME,
            compute::SCHEMA_KEY,
            compute::PREFIX,
            &compute::PARAMS,
        ),
        _ => {
            error!("[Config] Unknown board id {}", id);
            return;
        }
    };

    // Built and published first, before anything else touches the params
    let schema = build_schema(id, name, params);
    let schema_ke = match keyexpr::new(schema_key) {
        Ok(ke) => Some(ke),
        Err(e) => {
            error!("[Config] Invalid schema key '{}': {}", schema_key, e);
            None
        }
    };

    // Queries arrive here as owned copies. Schema queries carry no payload, so the key/parameter/payload capacities are small.
    static QUERY_CHANNEL: StaticCell<
        Channel<NoopRawMutex, FixedCapacityQueryableQuery<ZenohConfig, 64, 32, 32>, 2>,
    > = StaticCell::new();
    let query_channel: &'static _ = QUERY_CHANNEL.init(Channel::new());

    let queryable = match (schema, schema_ke) {
        (Some(schema), Some(ke)) => {
            if let Err(e) = session.put(ke, schema).finish().await {
                error!("[Config] Couldn't publish schema: {}", e);
            }

            match session
                .declare_queryable(ke)
                .channel(query_channel.dyn_sender(), query_channel.dyn_receiver())
                .finish()
                .await
            {
                Ok(q) => Some((q, ke, schema)),
                Err(e) => {
                    error!("[Config] Couldn't declare schema queryable: {}", e);
                    None
                }
            }
        }
        _ => None,
    };

    static CHANNEL: StaticCell<Channel<NoopRawMutex, FixedCapacitySample<128, 128>, 8>> =
        StaticCell::new();
    let channel: &'static _ = CHANNEL.init(Channel::new());

    let ke = match keyexpr::new(prefix) {
        Ok(ke) => ke,
        Err(e) => {
            error!("[Config] Invalid key expression '{}': {}", prefix, e);
            return;
        }
    };

    // Subscribe first so no update published during the query gets missed
    let subscriber = match session
        .declare_subscriber(ke)
        .channel(channel.dyn_sender(), channel.dyn_receiver())
        .finish()
        .await
    {
        Ok(sub) => sub,
        Err(e) => {
            error!("[Config] Couldn't declare subscriber: {}", e);
            return;
        }
    };

    // Startup query for whatever values already exist
    match session
        .declare_querier(ke)
        .timeout(Duration::from_secs(1))
        .finish()
        .await
    {
        Ok(querier) => {
            if let Err(e) = querier
                .get()
                .callback_sync(move |resp| on_query_reply(resp, params))
                .finish()
                .await
            {
                error!("[Config] Startup query failed, using defaults: {}", e);
            }
        }
        Err(e) => error!("[Config] Couldn't declare querier, using defaults: {}", e),
    }

    // Live updates
    let updates = async {
        while let Some(sample) = subscriber.recv().await {
            handle_update(sample.keyexpr().as_str(), sample.payload(), params);
        }
    };

    // Schema queries: reply with the encoded schema, then finalize so the
    // querier knows no more replies are coming (otherwise it waits for its timeout)
    let schema_queries = async {
        let Some((queryable, ke, schema)) = &queryable else {
            return;
        };
        while let Some(mut query) = queryable.recv().await {
            if let Err(e) = query.reply(ke, schema).await {
                error!("[Config] Couldn't reply to schema query: {}", e);
            }
            if let Err(e) = query.finalize().await {
                error!("[Config] Couldn't finalize schema query: {}", e);
            }
        }
    };

    // Run both for the life of the board
    join(updates, schema_queries).await;
}
