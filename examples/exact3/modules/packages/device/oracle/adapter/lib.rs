pub mod native;

#[cfg(test)]
mod tests;

use exact_module_door::streams::HostClockMode;
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub const PACKAGE_ID: &str = "@exact/device";

pub const NETWORK_SETTLE_BOUND_MS: u64 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConnectionKind {
    Unknown,
    None,
    Wifi,
    Cellular,
    Ethernet,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    pub connection: ConnectionKind,
    pub is_internet_reachable: Option<bool>,
    pub save_data: bool,
    pub expensive: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatterySnapshot {
    pub level: f64,
    pub charging: bool,
    pub low_power_mode: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaticDeviceInfo {
    pub os: String,
    pub arch: String,
    pub logical_cpus: usize,
}

mod kernel;
use kernel::*;
pub fn schema() -> ModuleSchema {
    let mut dst = vec![0; 16384];
    let n = dev_schema(&mut dst).unwrap();
    serde_json::from_slice(&dst[..n as usize]).unwrap()
}

#[derive(Clone, Default)]
pub struct DeviceReducer;
impl L1Reducer for DeviceReducer {
    fn initial_state(&self) -> ReducerState {
        let mut dst = [0; 512];
        let n = dev_initial(&mut dst).unwrap();
        serde_json::from_slice(&dst[..n as usize]).unwrap()
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        env: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let (tag, name, id, payload) = match input {
            ReducerInput::Call {
                operation,
                request_id,
                ..
            } => (1, operation.as_str(), *request_id, serde_json::Value::Null),
            ReducerInput::Stimulus { kind, payload } => (2, kind.as_str(), 0, payload.clone()),
            ReducerInput::StreamTick { stream_name } => {
                (3, stream_name.as_str(), 0, serde_json::Value::Null)
            }
            _ => (0, "", 0, serde_json::Value::Null),
        };
        let [session, durable, data] =
            [&state.session, &state.durable, &payload].map(|v| serde_json::to_vec(v).unwrap());
        let mut dst = vec![0; 1024 + 4 * (session.len() + durable.len() + data.len())];
        loop {
            let n = dev_step(
                tag,
                name.as_bytes(),
                id,
                env.now_ms,
                env.target.as_str().as_bytes(),
                &session,
                &durable,
                &data,
                &mut dst,
            )
            .unwrap();
            if n == u32::MAX {
                dst.resize(dst.len() * 2, 0);
                continue;
            }
            // This is the typed projection of K output. A resumed Value can
            // legitimately be nested more deeply than the text parser default.
            let mut decoder = serde_json::Deserializer::from_slice(&dst[..n as usize]);
            decoder.disable_recursion_limit();
            let (session, effects) = Deserialize::deserialize(&mut decoder).unwrap();
            decoder.end().unwrap();
            return (
                ReducerState {
                    session,
                    durable: state.durable.clone(),
                },
                effects,
            );
        }
    }
}
pub fn read_host_device_info() -> StaticDeviceInfo {
    let n = std::thread::available_parallelism().map_or(0, |n| n.get());
    StaticDeviceInfo {
        os: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
        logical_cpus: dev_logical_cpus(n as u64).unwrap() as usize,
    }
}
pub fn normalize_android_battery(level: f64, charging: bool, low: bool) -> BatterySnapshot {
    let mut f = [0; 2];
    let level = dev_battery(level, charging, low, &mut f).unwrap();
    BatterySnapshot {
        level,
        charging: f[0] != 0,
        low_power_mode: f[1] != 0,
    }
}
pub struct DeviceMonitorSession([u64; 11]);
fn pack(v: &NetworkSnapshot) -> u64 {
    v.connection as u64
        | (v.is_internet_reachable.map_or(0, |x| 1 + x as u64) << 3)
        | ((v.save_data as u64) << 5)
        | ((v.expensive as u64) << 6)
}
fn unpack(v: u64) -> NetworkSnapshot {
    use ConnectionKind::*;
    NetworkSnapshot {
        connection: [Unknown, None, Wifi, Cellular, Ethernet][(v & 7) as usize],
        is_internet_reachable: [Option::None, Some(false), Some(true)][((v >> 3) & 3) as usize],
        save_data: v & 32 != 0,
        expensive: v & 64 != 0,
    }
}
impl DeviceMonitorSession {
    pub fn new(mode: HostClockMode, start: u64) -> Self {
        let mut s = Self([0; 11]);
        dev_monitor(&mut s.0, 0, start, mode as u64, 0).unwrap();
        s
    }
    pub fn push_network(&mut self, now: u64, v: NetworkSnapshot) {
        dev_monitor(&mut self.0, 1, now, pack(&v), 0).unwrap();
    }
    pub fn push_battery(&mut self, now: u64, v: BatterySnapshot) {
        dev_monitor(
            &mut self.0,
            2,
            now,
            v.level.to_bits(),
            v.charging as u64 + 2 * v.low_power_mode as u64,
        )
        .unwrap();
    }
    fn read(&self, op: u32, now: u64) -> bool {
        dev_monitor(&mut self.0.clone(), op, now, 0, 0).unwrap() != 0
    }
    pub fn settled_network(&self, now: u64) -> Option<NetworkSnapshot> {
        self.read(3, now).then(|| unpack(self.0[4]))
    }
    pub fn is_settled(&self) -> bool {
        self.read(4, 0)
    }
    pub fn poll_network_clock(&mut self, now: u64) -> Option<NetworkSnapshot> {
        (dev_monitor(&mut self.0, 5, now, 0, 0).unwrap() != 0).then(|| unpack(self.0[4]))
    }
    pub fn poll_battery_clock(&mut self, now: u64) -> Option<BatterySnapshot> {
        (dev_monitor(&mut self.0, 6, now, 0, 0).unwrap() != 0).then(|| BatterySnapshot {
            level: f64::from_bits(self.0[5]),
            charging: self.0[6] & 1 != 0,
            low_power_mode: self.0[6] & 2 != 0,
        })
    }
    pub fn network_armed_deadline(&self) -> Option<u64> {
        self.read(7, 0).then_some(self.0[8])
    }
    pub fn destroy(&mut self) {
        dev_monitor(&mut self.0, 8, 0, 0, 0).unwrap();
    }
    pub fn is_destroyed(&self) -> bool {
        self.read(9, 0)
    }
}
