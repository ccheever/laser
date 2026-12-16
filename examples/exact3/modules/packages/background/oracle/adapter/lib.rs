// The generated bindings isolate unsafe FFI. All values below are ABI projections.
#[allow(dead_code)]
pub(crate) mod background;
mod codec;
mod limits;
use limits::{next_capacity, packed_size, window, words};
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
    let mut task = reg.task_id.as_str();
    // One nonblank piece witnesses a nonblank task. Keep UTF-8 scalars
    // intact and ask the same K validator about each piece.
    const CHUNK: usize = 1 << 16;
    while task.len() > CHUNK {
        let (part, tail) = task.split_at(task.floor_char_boundary(CHUNK));
        if k::bg_validate(part.as_bytes(), MIN_SYNC_INTERVAL_MS as u64, &mut [0; 128]).unwrap() == 0
        {
            task = part;
            break;
        }
        task = tail;
    }
    let msg = output(|b| k::bg_validate(task.as_bytes(), reg.min_interval_ms, b));
    if msg.is_empty() {
        Ok(())
    } else {
        Err(BackgroundError::InvalidConstraint(
            String::from_utf8(msg).unwrap(),
        ))
    }
}

fn string(dst: &mut Vec<u8>, s: &str) {
    dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    dst.extend(s.as_bytes());
}

// Each loan carries the original URL bytes and a parallel origin host
// window. K returns the number of host bytes consumed, including brackets.
// A missing origin is represented by a port outside u16.
pub(crate) fn segmented(
    grants: &SessionGrants,
    urls: &[&str],
    width: usize,
) -> Result<(), BackgroundError> {
    'hop: for (hop, &url) in urls.iter().enumerate() {
        let candidates = grants.url_origins.iter().flat_map(|(cap, list)| {
            list.iter().map(move |o| {
                (
                    cap.as_bytes(),
                    o.scheme.as_bytes(),
                    o.host.as_bytes(),
                    u32::from(o.port),
                )
            })
        });
        for (cap, scheme, host, port) in
            candidates.chain(std::iter::once((&[][..], &[][..], &[][..], 65536)))
        {
            let (mut state, mut offset, mut start) = (0, 0, 0);
            loop {
                let part = window(url.as_bytes(), start, width);
                start += part.len();
                // One byte beyond the longest recognized ASCII token
                // suffices to distinguish an overlong capability or scheme.
                let (used, request) = words(
                    k::bg_segment(
                        state,
                        part,
                        window(cap, 0, 10),
                        window(scheme, 0, 6),
                        window(host, offset, part.len() + 1),
                        port,
                        start == url.len(),
                    )
                    .unwrap(),
                );
                match request {
                    0 => unreachable!(),
                    1 => {
                        return Err(BackgroundError::InvalidRedirectUrl {
                            hop,
                            url: url.into(),
                        })
                    }
                    2 => break,
                    3 => continue 'hop,
                    next => {
                        state = u32::try_from(next).unwrap();
                        offset += used;
                    }
                }
            }
        }
        return Err(BackgroundError::RedirectGrantDenied {
            hop,
            url: url.into(),
        });
    }
    Ok(())
}

pub fn validate_redirect_chain(
    grants: &SessionGrants,
    urls: &[&str],
) -> Result<(), BackgroundError> {
    let fields = grants.url_origins.iter().flat_map(|(cap, list)| {
        list.iter()
            .flat_map(move |o| [cap.len(), o.scheme.len(), o.host.len(), 0])
    });
    if urls.len() == 1
        || packed_size(fields).is_none()
        || packed_size(urls.iter().map(|u| u.len())).is_none()
    {
        return segmented(grants, urls, 1 << 16);
    }
    let mut g = vec![];
    for (cap, list) in &grants.url_origins {
        for o in list {
            string(&mut g, cap);
            string(&mut g, &o.scheme);
            string(&mut g, &o.host);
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
