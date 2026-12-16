pub mod native;

#[cfg(test)]
mod tests;

use exact_module_door::streams::LossTolerantRecord;
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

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
                code @ (2 | 5..=9) => {
                    let mut buf = [0; 96];
                    let used = med_index_error(code, &session, &mut buf).unwrap();
                    panic!("{}", std::str::from_utf8(&buf[..used as usize]).unwrap());
                }
                // K reports the first overflowing operation before publication.
                // Perform that operation under this crate's overflow-checks.
                // Only a wrapping build can reach the retry.
                kind @ (3 | 4) => {
                    let x = std::hint::black_box(if kind == 3 { u64::MAX } else { 0 });
                    std::hint::black_box(if kind == 3 { x + 1 } else { x - 1 });
                    checked = false;
                    continue;
                }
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
pub struct CaptureSession([u64; 15], Vec<MedSlot>);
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
        let mut s = [0; 15];
        result(med_capture(&mut s, 0, cap as u64, 0, 0, 0).unwrap()).unwrap();
        Self(s, Vec::new())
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
        let value = MedSample {
            seq: v.seq,
            rate: v.sample_rate_hz,
            channels: v.channels,
            duration: v.duration_ms,
            peak: v.peak_permille.into(),
        };
        loop {
            let status = med_offer(&mut self.0, &mut self.1, &value).unwrap();
            if status <= u32::MAX as u64 {
                return result(status as u32);
            }
            self.1.resize(status as u32 as usize, MedSlot::default());
        }
    }
    pub fn drain_pcm_tap(&mut self, limit: usize) -> Vec<LossTolerantRecord<PcmChunk>> {
        let mut budget = [limit as u64];
        let mut records = Vec::new();
        let mut dst = vec![MedDelivery::default(); (self.1.len() + 1).min(4096)];
        loop {
            let n = med_take(&mut self.0, &self.1, &mut budget, &mut dst).unwrap();
            records.extend(dst[..n as usize].iter().map(|row| {
                let value = row.slot.sample;
                if row.gap != 0 {
                    LossTolerantRecord::Gap {
                        delivery_seq: row.delivery,
                        dropped_count: row.dropped,
                        first_lost_seq: row.first,
                        last_lost_seq: row.last,
                    }
                } else {
                    LossTolerantRecord::Item {
                        delivery_seq: row.delivery,
                        producer_seq: row.slot.producer,
                        value: PcmChunk {
                            seq: value.seq,
                            sample_rate_hz: value.rate,
                            channels: value.channels,
                            duration_ms: value.duration,
                            peak_permille: value.peak.try_into().unwrap(),
                        },
                    }
                }
            }));
            if budget[0] == 0 {
                return records;
            }
        }
    }
    pub fn destroy(&mut self) {
        result(med_capture(&mut self.0, 3, 0, 0, 0, 0).unwrap()).unwrap()
    }
}
