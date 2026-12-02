use crate::config::configdata::configdata_::v1_::ConfigData_::Values;
use crate::{ZenohConfig};
use atomic_float::AtomicF32;
use micropb::{MessageDecode, PbDecoder};
use core::str::from_utf8;
use core::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use core::time::Duration;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::channel::Channel;
use phf::phf_map;
use static_cell::StaticCell;
use zenoh_nostd::session::zenoh::{error, info, keyexpr};
use zenoh_nostd::session::*;

mod configdata {
    #![allow(clippy::all)]
    #![allow(nonstandard_style, unused, irrefutable_let_patterns)]
    // Let's assume that Example is the only message define in the .proto file that has been
    // converted into a Rust struct
    include!(concat!(env!("OUT_DIR"), "/configdata.rs"));
}

pub type ConfigData = configdata::configdata_::v1_::ConfigData;

/// Every param key must live under this prefix so one query + one subscriber covers them all
pub const PATH: &str = "NER_CONF/SEND/*";

// Each param starts at its default and is overwritten when zenoh sends a value
pub static MAX_TORQ: IntData = IntData::new(0);
pub static MAX_TEMP: FloatData = FloatData::new(0.0);
pub static SHUTDOWN_ENABLED: BoolData = BoolData::new(true);

static PARAMS: phf::Map<&'static str, Param> = phf_map! {
    "NER_CONF/SEND/max_torq" => Param::Int(&MAX_TORQ),
    "NER_CONF/SEND/max_temp" => Param::Float(&MAX_TEMP),
    "NER_CONF/SEND/shutdown_enabled" => Param::Bool(&SHUTDOWN_ENABLED),
};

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
}

pub struct IntData {
    value: AtomicI32,
}
impl IntData {
    const fn new(default: i32) -> Self {
        Self {
            value: AtomicI32::new(default),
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
}
impl FloatData {
    const fn new(default: f32) -> Self {
        Self {
            value: AtomicF32::new(default),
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
}
impl BoolData {
    const fn new(default: bool) -> Self {
        Self {
            value: AtomicBool::new(default),
        }
    }
    pub fn get(&self) -> bool {
        self.value.load(Ordering::Relaxed)
    }
    fn set(&self, v: bool) {
        self.value.store(v, Ordering::Relaxed);
    }
}

/// Route a key and protobuf payload from zenoh to the matching param
fn handle_update(key: &str, payload: &[u8]) {
    // Look up first so unknown keys skip the decode
    let Some(param) = PARAMS.get(key) else {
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
fn on_query_reply(resp: &GetResponse<'_>) {
    match resp {
        GetResponse::Ok(reply) => handle_update(reply.keyexpr().as_str(), reply.payload()),
        GetResponse::Err(reply) => error!(
            "[Config] Query error from '{}': {:?}",
            reply.keyexpr().as_str(),
            from_utf8(reply.payload())
        ),
    }
}

/// Queries every param once, then keeps them updated from a subscriber
#[embassy_executor::task]
pub async fn config_task(session: &'static Session<'static, ZenohConfig>) {
    static CHANNEL: StaticCell<Channel<NoopRawMutex, FixedCapacitySample<128, 128>, 8>> =
        StaticCell::new();
    let channel: &'static _ = CHANNEL.init(Channel::new());

    let ke = match keyexpr::new(PATH) {
        Ok(ke) => ke,
        Err(e) => {
            error!("[Config] Invalid key expression '{}': {}", PATH, e);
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
            if let Err(e) = querier.get().callback_sync(on_query_reply).finish().await {
                error!("[Params] Startup query failed, using defaults: {}", e);
            }
        }
        Err(e) => error!("[Params] Couldn't declare querier, using defaults: {}", e),
    }

    // Live updates
    while let Some(sample) = subscriber.recv().await {
        handle_update(sample.keyexpr().as_str(), sample.payload());
    }
}
