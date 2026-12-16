pub mod native;

#[cfg(test)]
mod tests;

use exact_module_door::streams::LossTolerantRecord;
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};

pub const PACKAGE_ID: &str = "@exact/media";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AudioCodec {
    Rfc6716Voice,
    Aac,
    Pcm16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PcmChunk {
    pub seq: u64,
    pub sample_rate_hz: u32,
    pub channels: u8,
    pub duration_ms: u32,

    pub peak_permille: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordingOutput {
    pub container: String,
    pub duration_ms: u64,
    pub has_audio: bool,
    pub has_video: bool,
    pub fragmented_mp4: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaError {
    Destroyed,
    AlreadyRecording,
    NotRecording,
    InvalidConfig(String),
    Unavailable(String),
}

pub const PCM_TAP_CAPACITY: u32 = 32;

mod kernel;
mod pieces;
use kernel::*;
pub fn schema() -> ModuleSchema {
    let mut dst = vec![0; 16384];
    let n = med_schema(&mut dst).unwrap();
    serde_json::from_slice(&dst[..n as usize]).unwrap()
}

#[derive(Clone, Default)]
pub struct MediaReducer;
impl L1Reducer for MediaReducer {
    fn initial_state(&self) -> ReducerState {
        let mut dst = [0; 512];
        let n = med_initial(&mut dst).unwrap();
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
        let mut checked = true;
        loop {
            let n = med_profile_step(
                tag,
                pieces::bounded(name),
                id,
                env.now_ms,
                env.target.as_str().as_bytes(),
                &session,
                &durable,
                &data,
                checked,
                &mut dst,
            )
            .unwrap();
            if n == u32::MAX {
                dst.resize(pieces::grow(dst.len(), 0), 0);
                continue;
            }
            match u32::MAX - n {
                2 => index_panic(&state.session, "recording"),
                // K reports the first overflowing operation before publication.
                // Perform that operation under this crate's overflow-checks.
                // Only a wrapping build can reach the retry.
                kind @ (3 | 4) => {
                    let x = std::hint::black_box(if kind == 3 { u64::MAX } else { 0 });
                    std::hint::black_box(if kind == 3 { x + 1 } else { x - 1 });
                    checked = false;
                    continue;
                }
                5 => index_panic(&state.session["pendingGap"], "last"),
                6 => index_panic(&state.session, "recordedBoxes"),
                7 => index_panic(&state.session, "pcmCapacity"),
                8 => index_panic(&state.session, "nextProducerSeq"),
                9 => index_panic(&state.session, "pcmRing"),
                _ => {}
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
fn index_panic(value: &Json, key: &str) -> ! {
    let kind = match value {
        Json::Array(_) => "array",
        Json::String(_) => "string",
        Json::Bool(_) => "boolean",
        Json::Number(_) => "number",
        _ => unreachable!(),
    };
    panic!("cannot access key {key:?} in JSON {kind}")
}
pub struct CaptureSession(Vec<u64>);
fn meta(code: u32) -> String {
    let mut b = [0; 80];
    let n = med_metadata(code, &mut b).unwrap();
    String::from_utf8(b[..n as usize].to_vec()).unwrap()
}
fn result(code: u32) -> Result<(), MediaError> {
    match code {
        0 => Ok(()),
        1 => Err(MediaError::Destroyed),
        2 => Err(MediaError::AlreadyRecording),
        3 => Err(MediaError::NotRecording),
        4 => Err(MediaError::InvalidConfig(meta(4))),
        _ => unreachable!(),
    }
}
impl CaptureSession {
    pub fn new(cap: u32) -> Self {
        let mut s = vec![0; 13];
        result(med_capture(&mut s, 0, cap as u64, 0, 0, 0).unwrap()).unwrap();
        Self(s)
    }
    pub fn start_recording(
        &mut self,
        a: bool,
        v: bool,
        codec: AudioCodec,
        t: u64,
    ) -> Result<(), MediaError> {
        result(med_capture(&mut self.0, 1, t, a as u64, v as u64, codec as u64).unwrap())
    }
    pub fn stop_recording(&mut self, t: u64) -> Result<RecordingOutput, MediaError> {
        result(med_capture(&mut self.0, 2, t, 0, 0, 0).unwrap())?;
        Ok(RecordingOutput {
            container: meta(0),
            duration_ms: self.0[5],
            has_audio: self.0[2] != 0,
            has_video: self.0[3] != 0,
            fragmented_mp4: self.0[4] != 0,
        })
    }
    pub fn push_pcm_chunk(&mut self, v: PcmChunk) -> Result<(), MediaError> {
        loop {
            let code = med_push(
                &mut self.0,
                v.seq,
                v.sample_rate_hz.into(),
                v.channels.into(),
                v.duration_ms.into(),
                v.peak_permille.into(),
            )
            .unwrap();
            if code != 5 {
                return result(code);
            }
            self.0.resize(pieces::grow(self.0.len(), 0), 0)
        }
    }
    pub fn drain_pcm_tap(&mut self, limit: usize) -> Vec<LossTolerantRecord<PcmChunk>> {
        // A complete drain can contain more than u32::MAX output words.
        let mut remaining = limit.max(1);
        let mut records = Vec::new();
        let rows = remaining.min(4096).min(self.0.len() / 6 + 1);
        let mut dst = vec![0; 8 * rows];
        loop {
            let batch = rows.min(remaining);
            let n = med_drain(&mut self.0, batch as u64, &mut dst).unwrap() as usize;
            records.extend(dst[..8 * n].chunks_exact(8).map(|v| {
                if v[1] != 0 {
                    LossTolerantRecord::Gap {
                        delivery_seq: v[0],
                        dropped_count: v[1],
                        first_lost_seq: v[2],
                        last_lost_seq: v[3],
                    }
                } else {
                    LossTolerantRecord::Item {
                        delivery_seq: v[0],
                        producer_seq: v[2],
                        value: PcmChunk {
                            seq: v[3],
                            sample_rate_hz: u32::try_from(v[4]).unwrap(),
                            channels: u8::try_from(v[5]).unwrap(),
                            duration_ms: u32::try_from(v[6]).unwrap(),
                            peak_permille: u16::try_from(v[7]).unwrap(),
                        },
                    }
                }
            }));
            remaining -= n;
            if remaining == 0 || n < batch {
                return records;
            }
        }
    }
    pub fn destroy(&mut self) {
        result(med_capture(&mut self.0, 3, 0, 0, 0, 0).unwrap()).unwrap()
    }
}
