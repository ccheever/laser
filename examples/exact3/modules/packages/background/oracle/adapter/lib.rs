// The generated bindings isolate unsafe FFI. All values below are ABI projections.
#[allow(dead_code)]
pub(crate) mod background;
mod codec;
mod limits;
use limits::{append_size, next_capacity, words};
pub mod native;
#[cfg(all(test, target_os = "macos"))]
mod swift_tests;
#[cfg(test)]
mod tests;

use background as k;
use exact_module_door::SessionGrants;
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;

pub const PACKAGE_ID: &str = "@exact/background";
pub const MIN_SYNC_INTERVAL_MS: i64 = 15_000;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskConstraints {
    pub unmetered: bool,
    pub charging: bool,
    pub discretionary: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncRegistration {
    pub task_id: String,
    pub min_interval_ms: u64,
    pub constraints: TaskConstraints,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackgroundError {
    Destroyed,
    RedirectGrantDenied { hop: usize, url: String },
    InvalidRedirectUrl { hop: usize, url: String },
    InvalidConstraint(String),
    UnknownTask(String),
}

// Project the error tags emitted by bg_schedule, bg_list and bg_wake.
fn native_result<T: DeserializeOwned>(reply: Json) -> Result<T, BackgroundError> {
    serde_json::from_value::<Result<T, Json>>(reply)
        .unwrap()
        .map_err(|mut tag| {
            if tag == "Destroyed" {
                BackgroundError::Destroyed
            } else if let Some(id) = tag.get_mut("UnknownTask") {
                BackgroundError::UnknownTask(serde_json::from_value(id.take()).unwrap())
            } else {
                BackgroundError::InvalidConstraint(
                    serde_json::from_value(tag["InvalidConstraint"].take()).unwrap(),
                )
            }
        })
}

fn bytes(v: impl Serialize) -> Vec<u8> {
    serde_json::to_vec(&v).unwrap()
}
fn decode<T: DeserializeOwned>(s: &[u8]) -> T {
    serde_json::from_slice(s).unwrap()
}
fn output(mut f: impl FnMut(&mut [u8]) -> Result<u32, k::LaserError>) -> Vec<u8> {
    let mut buf = vec![0; 128];
    loop {
        let n = f(&mut buf).unwrap();
        if n == u32::MAX {
            buf.resize(next_capacity(buf.len()), 0);
            continue;
        }
        assert_ne!(n, u32::MAX - 1, "invalid background transport");
        let n = usize::try_from(n).unwrap();
        assert!(n <= buf.len());
        buf.truncate(n);
        return buf;
    }
}
pub fn validate_sync_registration(reg: &SyncRegistration) -> Result<(), BackgroundError> {
    let msg = output(|b| k::bg_validate(reg.task_id.as_bytes(), reg.min_interval_ms, b));
    if msg.is_empty() {
        Ok(())
    } else {
        Err(BackgroundError::InvalidConstraint(
            String::from_utf8(msg).unwrap(),
        ))
    }
}

fn string(dst: &mut Vec<u8>, s: &str) {
    let prefix = append_size(dst.len(), 4);
    let end = append_size(usize::try_from(prefix).unwrap(), s.len());
    dst.extend((end - prefix).to_le_bytes());
    dst.extend(s.as_bytes());
}
pub fn validate_redirect_chain(
    grants: &SessionGrants,
    urls: &[&str],
) -> Result<(), BackgroundError> {
    let mut g = vec![];
    for (cap, list) in &grants.url_origins {
        for o in list {
            string(&mut g, cap);
            string(&mut g, &o.scheme);
            string(&mut g, &o.host);
            append_size(g.len(), 4);
            g.extend(u32::from(o.port).to_le_bytes());
        }
    }
    let mut u = vec![];
    for url in urls {
        string(&mut u, url)
    }
    let status = k::bg_redirect(&g, &u).unwrap();
    let (hop, tag) = words(status);
    match tag {
        0 => Ok(()),
        1 => Err(BackgroundError::InvalidRedirectUrl {
            hop,
            url: urls[hop].into(),
        }),
        2 => Err(BackgroundError::RedirectGrantDenied {
            hop,
            url: urls[hop].into(),
        }),
        _ => unreachable!(),
    }
}
pub fn schema() -> ModuleSchema {
    decode(&output(k::bg_schema))
}
pub fn registered_sync_ids(durable: &Json) -> BTreeMap<String, u64> {
    let s = bytes(durable);
    decode(&output(|b| k::bg_ids(&s, b)))
}
pub struct BackgroundReducer;
impl L1Reducer for BackgroundReducer {
    fn initial_state(&self) -> ReducerState {
        decode(&output(k::bg_initial))
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        _: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let s = bytes([json!(state), json!(input)]);
        let reply = output(|b| k::bg_step(&s, &mut vec![0; b.len()], &mut vec![0; b.len()], b));
        if reply.first() == Some(&b'{') {
            let mut refusal: Json = decode(&reply);
            std::panic::panic_any(
                serde_json::from_value::<String>(refusal["panic"].take()).unwrap(),
            );
        }
        decode(&reply)
    }
}
