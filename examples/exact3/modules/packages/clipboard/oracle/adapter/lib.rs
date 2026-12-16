#![deny(unsafe_code)]
#[cfg(any(target_os = "ios", target_os = "macos", test))]
mod apple_writer;
#[cfg(test)]
mod apple_writer_tests;
pub mod ffi;
mod identity;
#[allow(unsafe_code)]
mod kernel;
pub mod native;
#[cfg(test)]
mod native_tests;
mod sanitize;
#[cfg(test)]
mod tests;
pub mod writer;
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
pub use identity::PACKAGE_ID;
use kernel::*;
pub use sanitize::{
    crc32_ieee, sanitize_html, sanitize_png, SanitizeError, ALLOWED_PNG_CHUNKS, ALLOWED_TAGS,
    DROP_BODY_TAGS, MAX_CLIPBOARD_BYTES, MAX_DEPTH,
};
use serde_json::{json, Value as Json};
#[cfg(test)]
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn grow(cap: usize) -> usize {
    let next = clip_grow(cap as u64).unwrap();
    assert_ne!(next, 0, "K loan exceeds portable address space");
    next as usize
}

mod projection;
pub use projection::schema;
#[derive(Default)]
pub struct ClipboardTempTracker {
    rows: Vec<u32>,
    handles: Vec<Option<PathBuf>>,
}
impl ClipboardTempTracker {
    fn request(&mut self, op: u32, path: &Path, time: u64) -> (u32, usize) {
        let mut at = 0;
        loop {
            let current = if at == 0 {
                &[][..]
            } else {
                self.handles[at as usize / 6]
                    .as_ref()
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes()
            };
            let r = clip_tracker(
                &mut self.rows,
                at,
                path.as_os_str().as_encoded_bytes(),
                current,
                op,
                time,
            )
            .unwrap();
            match r >> 32 {
                1 => self.rows.resize(grow(self.rows.len()), 0),
                5 => at = r as u32,
                tag => return (tag as u32, r as u32 as usize / 6),
            }
        }
    }
    pub fn track(&mut self, path: PathBuf, expires_at_ms: u64) {
        if let (2, i) = self.request(1, &path, expires_at_ms) {
            if self.handles.len() <= i {
                self.handles.resize_with(i + 1, || None);
            }
            self.handles[i] = Some(path);
        }
    }
    pub fn paths(&self) -> Vec<PathBuf> {
        let mut slots = vec![0; self.rows.get(3).copied().unwrap_or_default() as usize];
        let count = clip_paths(&self.rows, &mut slots).unwrap() as usize;
        slots[..count]
            .iter()
            .map(|&n| self.handles[n as usize / 6].as_ref().unwrap().clone())
            .collect()
    }
    fn detach(&mut self, slot: usize) -> PathBuf {
        let swap = self.rows[4] as usize / 6;
        if swap != 0 {
            self.handles.swap(slot, swap);
        }
        self.handles[slot].take().unwrap()
    }
    fn cleanup(&mut self, op: u32, time: u64) -> usize {
        let mut count = 0;
        while let (4, i) = self.request(op, Path::new(""), time) {
            let _ = std::fs::remove_file(self.detach(i));
            count += 1;
        }
        count
    }
    pub fn sweep_expired(&mut self, now: u64) -> usize {
        self.cleanup(3, now)
    }
    pub fn discard(&mut self, path: &Path) -> bool {
        if let (4, i) = self.request(2, path, 0) {
            self.detach(i);
            let _ = std::fs::remove_file(path);
            return true;
        }
        false
    }
    pub fn destroy(&mut self) -> usize {
        self.cleanup(4, 0)
    }
}

fn number_loan(values: &[Json]) -> Vec<u64> {
    values
        .iter()
        .map(|v| v.as_u64().unwrap_or(u64::MAX))
        .collect()
}

// A refused array can exceed the portable slice width. Only lend bounded
// windows, retaining the full length and checking for a later type error.
fn oversized_numbers(total: u64, values: &[Json]) -> u32 {
    let mut action = 0;
    for chunk in values.chunks(65536) {
        action = clip_check_numbers(total, &number_loan(chunk)).unwrap();
        if action == 6 {
            break;
        }
    }
    action
}

pub struct ClipboardReducer;
impl L1Reducer for ClipboardReducer {
    fn initial_state(&self) -> ReducerState {
        projection::initial()
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        _: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let (name, id, args) = match input {
            ReducerInput::Call {
                operation,
                request_id,
                args,
            } => (operation.as_str(), *request_id, Some(args)),
            _ => ("", 0, None),
        };
        // All four operation names are shorter than this prefix. A longer
        // name remains unknown without lending an unbounded slice.
        let bytes = name.as_bytes();
        let op = clip_op(bytes.get(..32).unwrap_or(bytes)).unwrap();
        let arg = args.and_then(|a| a.get(["", "", "text", "html", "png"][op as usize]));
        let text = match op {
            2 | 3 => arg.and_then(Json::as_str).unwrap_or_default(),
            _ => "",
        };
        let array = arg.filter(|_| op == 4).and_then(Json::as_array);
        let mut refusal = None;
        let numbers = match array {
            Some(v) if !clip_limit(v.len() as u64).unwrap() => {
                refusal = Some(oversized_numbers(v.len() as u64, v));
                Vec::new()
            }
            Some(v) => number_loan(v),
            None => Vec::new(),
        };
        let mut next = state.clone();
        let mut lengths = [0; 2];
        let mut cap = clip_reserve(op, text.len() as u64, numbers.len() as u64).unwrap() as usize;
        let mut slots = [0u64; 5];
        let mut scratch = vec![0; cap];
        let result = loop {
            let mut clean = vec![0; cap];
            let mut plain = vec![0; cap];
            let selected = clip_text_action(text.len() as u64, op).unwrap();
            let action = if let Some(code) = refusal {
                code
            } else if selected == 5 {
                5
            } else {
                clip_reduce(
                    selected,
                    text.as_bytes(),
                    array.is_some(),
                    &numbers,
                    &mut scratch,
                    &mut clean,
                    &mut plain,
                    &mut lengths,
                )
                .unwrap()
            };
            if action == 7 {
                cap = grow(cap);
                continue;
            }
            if !clip_publish(action, id, &mut slots).unwrap() {
                return (next, vec![]);
            }
            let html = std::str::from_utf8(&clean[..lengths[0] as usize]).unwrap();
            let projected = std::str::from_utf8(&plain[..lengths[1] as usize]).unwrap();
            let field =
                |index: u64| [None, Some(text), Some(projected), Some(html)][index as usize];
            if slots[1] != 0 {
                next.session = json!({"text":field(slots[2]),"html":field(slots[3])});
            }
            break match slots[4] {
                0 => Ok(Json::Null),
                1 => Ok(json!({"text":state.session["text"]})),
                2 => Ok(json!(html)),
                3 => Err("PAYLOAD_TOO_LARGE".into()),
                4 => Err("INVALID_PNG".into()),
                _ => unreachable!(),
            };
        };
        (
            next,
            vec![ReducerEffect::Reply {
                request_id: slots[0],
                result,
            }],
        )
    }
}
