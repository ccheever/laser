pub mod native;
#[cfg(test)]
mod tests;

use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeSet;

pub const PACKAGE_ID: &str = "@exact/photos";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MediaKind {
    Image,
    Video,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhotosError {
    Destroyed,
    UnsafeMediaUri(String),
    UnsupportedMime(String),
    FileTooLarge { bytes: u64, limit: u64 },
    SelectionLimitExceeded { count: usize, limit: usize },
    InvalidAssetId(String),
    Io(String),
    Cancelled,
}

use serde_json::Value as Json;

mod kernel;
mod pieces;
use kernel::*;
pub fn schema() -> ModuleSchema {
    let mut dst = vec![0; 16384];
    let n = ph_schema(&mut dst).unwrap();
    serde_json::from_slice(&dst[..n as usize]).unwrap()
}

#[derive(Clone, Default)]
pub struct PhotosReducer;
impl L1Reducer for PhotosReducer {
    fn initial_state(&self) -> ReducerState {
        let mut dst = [0; 512];
        let n = ph_initial(&mut dst).unwrap();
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
            let n = ph_step(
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
fn scan(s: &str, compact: &mut [u8; 128]) -> PhUri {
    let mut state = PhUri::default();
    let mut chunks = pieces::chunks(s).peekable();
    loop {
        let part = chunks.next().unwrap_or("");
        let last = chunks.peek().is_none();
        ph_scan(&mut state, compact, part.as_bytes(), last).unwrap();
        if last {
            return state;
        }
    }
}
fn uri_loan<'a>(s: &str, compact: &'a mut [u8; 128]) -> &'a [u8] {
    let state = scan(s, compact);
    &compact[..state.used as usize]
}
pub fn validate_android_media_uri(s: &str) -> Result<MediaKind, PhotosError> {
    match scan(s, &mut [0; 128]).kind {
        1 => Ok(MediaKind::Image),
        2 => Ok(MediaKind::Video),
        _ => Err(PhotosError::UnsafeMediaUri(s.into())),
    }
}
#[derive(Default)]
pub struct PhotosSession(Vec<u64>);
impl PhotosSession {
    fn load(&mut self, op: u32, id: u64, uri: Option<&str>) -> u64 {
        loop {
            let v = ph_requests(
                &mut self.0,
                op,
                id,
                uri.is_some(),
                uri_loan(uri.unwrap_or_default(), &mut [0; 128]),
            )
            .unwrap();
            if v as u32 != 4 {
                return v;
            }
            self.0.resize((v >> 32) as usize, 0)
        }
    }
    pub fn begin_load(&mut self, id: u64, uri: Option<&str>) -> Result<(), PhotosError> {
        match self.load(1, id, uri) {
            0 => Ok(()),
            2 => Err(PhotosError::Destroyed),
            3 => Err(PhotosError::UnsafeMediaUri(uri.unwrap().into())),
            _ => unreachable!(),
        }
    }
    pub fn cancel_load(&mut self, id: u64) -> bool {
        self.load(2, id, None) == 1
    }
    pub fn in_flight_count(&self) -> usize {
        self.0.get(1).copied().unwrap_or(0) as usize
    }
    pub fn destroy(&mut self) {
        self.load(4, 0, None);
    }
}
