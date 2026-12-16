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
mod pieces;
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
        let mut table = pieces::Strings::default();
        let [session, durable, data] =
            [&state.session, &state.durable, &payload].map(|v| table.wire(v));
        let estimate = session.len() + durable.len() + data.len();
        let mut dst = vec![0; (1024 + 4 * estimate).min(pieces::MAX)];
        loop {
            let n = dev_step(
                tag,
                pieces::bounded(name),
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
                dst.resize(pieces::grow(dst.len(), 0), 0);
                continue;
            }
            let (session, effects) = table.decode(&dst[..n as usize]);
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
fn snapshot(r: DevReading) -> NetworkSnapshot {
    use ConnectionKind::*;
    NetworkSnapshot {
        connection: [Unknown, None, Wifi, Cellular, Ethernet][r.connection as usize],
        is_internet_reachable: [Option::None, Some(false), Some(true)][r.reachable as usize],
        save_data: r.save != 0,
        expensive: r.expensive != 0,
    }
}
fn unpack(v: u64) -> NetworkSnapshot {
    let mut r = DevReading::default();
    assert!(dev_tick(&mut [0; 11], &mut r, 10, 0, v).unwrap());
    snapshot(r)
}
impl DeviceMonitorSession {
    pub fn new(mode: HostClockMode, start: u64) -> Self {
        let mut s = Self([0; 11]);
        dev_tick(&mut s.0, &mut DevReading::default(), 0, start, mode as u64).unwrap();
        s
    }
    pub fn push_network(&mut self, now: u64, v: NetworkSnapshot) {
        let mut r = DevReading {
            connection: v.connection as u32,
            reachable: v.is_internet_reachable.map_or(0, |x| 1 + x as u32),
            save: v.save_data as u32,
            expensive: v.expensive as u32,
            ..Default::default()
        };
        dev_tick(&mut self.0, &mut r, 1, now, 0).unwrap();
    }
    pub fn push_battery(&mut self, now: u64, v: BatterySnapshot) {
        let mut r = DevReading {
            level: v.level.to_bits(),
            charging: v.charging as u32,
            low: v.low_power_mode as u32,
            ..Default::default()
        };
        dev_tick(&mut self.0, &mut r, 2, now, 0).unwrap();
    }
    fn observe(&mut self, op: u32, now: u64) -> Option<DevReading> {
        let mut r = DevReading::default();
        dev_tick(&mut self.0, &mut r, op, now, 0)
            .unwrap()
            .then_some(r)
    }
    pub fn settled_network(&self, now: u64) -> Option<NetworkSnapshot> {
        Self(self.0).observe(3, now).map(snapshot)
    }
    pub fn is_settled(&self) -> bool {
        Self(self.0).observe(4, 0).is_some()
    }
    pub fn poll_network_clock(&mut self, now: u64) -> Option<NetworkSnapshot> {
        self.observe(5, now).map(snapshot)
    }
    pub fn poll_battery_clock(&mut self, now: u64) -> Option<BatterySnapshot> {
        self.observe(6, now).map(|r| BatterySnapshot {
            level: f64::from_bits(r.level),
            charging: r.charging != 0,
            low_power_mode: r.low != 0,
        })
    }
    pub fn network_armed_deadline(&self) -> Option<u64> {
        Self(self.0).observe(7, 0).map(|r| r.deadline)
    }
    pub fn destroy(&mut self) {
        self.observe(8, 0);
    }
    pub fn is_destroyed(&self) -> bool {
        Self(self.0).observe(9, 0).is_some()
    }
}
