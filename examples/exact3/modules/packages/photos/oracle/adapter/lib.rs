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
        let [session, durable, data] =
            [&state.session, &state.durable, &payload].map(|v| serde_json::to_vec(v).unwrap());
        let mut dst = vec![0; 1024 + 4 * (session.len() + durable.len() + data.len())];
        loop {
            let n = ph_step(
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
pub fn validate_android_media_uri(s: &str) -> Result<MediaKind, PhotosError> {
    match ph_validate_android_media_uri(s.as_bytes()).unwrap() {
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
            let v = ph_load(
                &mut self.0,
                op,
                id,
                uri.is_some(),
                uri.unwrap_or_default().as_bytes(),
            )
            .unwrap();
            if v != 4 {
                return v;
            }
            self.0.resize(self.0.len() * 2 + 4, 0)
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
