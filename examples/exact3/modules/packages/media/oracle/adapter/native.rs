use crate::kernel::*;

use crate::{AudioCodec, MediaError, PcmChunk, RecordingOutput, PACKAGE_ID};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry};
use exact_module_door::streams::LossTolerantRecord;
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use serde_json::{json, Value as Json};
use std::collections::hash_map::RandomState;
use std::collections::BTreeMap;
use std::hash::BuildHasher;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_RECORDING_DURATION_MS: u64 = 10 * 60 * 1000;

pub const MAX_CAPTURE_BYTES: usize = 64 * 1024 * 1024;

pub trait MediaEdge: Send {
    fn start_audio_recording(
        &mut self,
        now_ms: u64,
        codec: AudioCodec,
    ) -> Result<PathBuf, MediaError>;
    fn push_pcm_chunk(&mut self, chunk: PcmChunk) -> Result<(), MediaError>;
    fn drain_pcm_tap(&mut self, max_batch: usize) -> Vec<LossTolerantRecord<PcmChunk>>;
    fn stop_recording(&mut self, now_ms: u64) -> Result<RecordingOutput, MediaError>;
    fn capture_photo(&mut self) -> Result<PathBuf, MediaError>;
    fn temp_file_count(&self) -> usize;
    fn destroy(&mut self) -> usize;
    fn is_destroyed(&self) -> bool;
}

#[derive(Default)]
pub struct UnboundMediaEdge {
    state: [u64; 1],
}

fn text(code: u32, arg: &str) -> String {
    let mut dst = vec![0; arg.len() + 128];
    let n = med_text(code, arg.as_bytes(), &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
pub fn create_unique_capture_file(
    dir: &Path,
    tag: u64,
    seq: u64,
    prefix: &str,
    ext: &str,
    contents: &[u8],
) -> Result<PathBuf, MediaError> {
    let mut attempt = [0];
    let mut action = med_file(&mut attempt, 0, contents.len() as u64).unwrap();
    let mut path = PathBuf::new();
    let mut handle = None;
    let mut error = String::new();
    let invalid = |code, e: std::io::Error| MediaError::InvalidConfig(text(code, &e.to_string()));
    loop {
        let event = match action {
            1 => {
                std::fs::create_dir_all(dir).map_err(|e| invalid(26, e))?;
                1
            }
            2 => {
                let nanos = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_nanos() as u64);
                let rng = RandomState::new();
                let mut buf = vec![0; 128 + prefix.len() + ext.len()];
                let n = med_filename(
                    prefix.as_bytes(),
                    ext.as_bytes(),
                    std::process::id().into(),
                    tag,
                    seq,
                    nanos,
                    attempt[0],
                    rng.hash_one(0u64),
                    rng.hash_one(1u64),
                    &mut buf,
                )
                .unwrap();
                path = dir.join(std::str::from_utf8(&buf[..n as usize]).unwrap());
                match std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)
                {
                    Ok(f) => {
                        handle = Some(f);
                        3
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => 2,
                    Err(e) => return Err(invalid(27, e)),
                }
            }
            3 => match handle.as_mut().unwrap().write_all(contents) {
                Ok(()) => 5,
                Err(e) => {
                    error = e.to_string();
                    4
                }
            },
            4 => {
                let _ = std::fs::remove_file(&path);
                return Err(MediaError::InvalidConfig(text(28, &error)));
            }
            5 => return Ok(path),
            6 => return Err(MediaError::InvalidConfig(text(20, ""))),
            7 => return Err(MediaError::InvalidConfig(text(21, ""))),
            _ => unreachable!(),
        };
        action = med_file(&mut attempt, event, 0).unwrap()
    }
}
impl UnboundMediaEdge {
    fn refusal(&self, op: u32) -> MediaError {
        match med_bridge(&mut self.state.clone(), op).unwrap() {
            1 => MediaError::Destroyed,
            3 => MediaError::NotRecording,
            n => MediaError::Unavailable(text(n, "")),
        }
    }
}
impl MediaEdge for UnboundMediaEdge {
    fn start_audio_recording(&mut self, _: u64, _: AudioCodec) -> Result<PathBuf, MediaError> {
        Err(self.refusal(0))
    }
    fn stop_recording(&mut self, _: u64) -> Result<RecordingOutput, MediaError> {
        Err(self.refusal(1))
    }
    fn capture_photo(&mut self) -> Result<PathBuf, MediaError> {
        Err(self.refusal(2))
    }
    fn push_pcm_chunk(&mut self, _: PcmChunk) -> Result<(), MediaError> {
        Err(self.refusal(3))
    }
    fn drain_pcm_tap(&mut self, _: usize) -> Vec<LossTolerantRecord<PcmChunk>> {
        Vec::with_capacity(med_bridge(&mut self.state, 7).unwrap() as usize)
    }
    fn temp_file_count(&self) -> usize {
        med_bridge(&mut self.state.clone(), 6).unwrap() as usize
    }
    fn destroy(&mut self) -> usize {
        med_bridge(&mut self.state, 4).unwrap() as usize
    }
    fn is_destroyed(&self) -> bool {
        med_bridge(&mut self.state.clone(), 5).unwrap() != 0
    }
}
pub struct MediaNativeHost<E: MediaEdge> {
    edge: E,
    s: [u64; 3],
    codec: [u8; 1],
    paths: [PathBuf; 2],
}
impl<E: MediaEdge> MediaNativeHost<E> {
    pub fn new(edge: E) -> Self {
        Self {
            edge,
            s: [0; 3],
            codec: [0],
            paths: Default::default(),
        }
    }
    pub fn edge(&self) -> &E {
        &self.edge
    }
    pub fn is_destroyed(&self) -> bool {
        self.edge.is_destroyed()
    }
    pub fn last_audio_path(&self) -> Option<&Path> {
        (self.s[1] != 0).then_some(&self.paths[0])
    }
    pub fn last_photo_path(&self) -> Option<&Path> {
        (self.s[2] != 0).then_some(&self.paths[1])
    }
    pub fn set_clock(&mut self, now: u64) {
        med_host(&mut self.s, 0, 0, 0, now).unwrap();
    }
    pub fn push_pcm_chunk(&mut self, v: PcmChunk) -> Result<(), MediaError> {
        self.edge.push_pcm_chunk(v)
    }
    pub fn drain_pcm_tap(&mut self, n: usize) -> Vec<LossTolerantRecord<PcmChunk>> {
        self.edge.drain_pcm_tap(n)
    }
    pub fn destroy(&mut self, d: &mut ModuleDoor, c: &mut HostCoordinatorRegistry) -> usize {
        let n = self.edge.destroy();
        d.destroy(c);
        n
    }
    fn admit(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        op: u32,
        fg: bool,
        now: u64,
    ) -> Result<u64, DoorError> {
        let fg = med_admission(op, fg, &mut self.codec).unwrap();
        let (ctx, a) = d.admit_call(
            c,
            PACKAGE_ID,
            &text(op, ""),
            &BTreeMap::new(),
            owner,
            CallOrigin::App,
            false,
            fg,
            false,
            None,
            None,
        )?;
        let event = if matches!(a, Admission::Queued(_)) {
            1
        } else {
            2
        };
        let action = med_host(&mut self.s, event, op, 0, now).unwrap();
        if action >= 10 {
            d.cancel_call(c, ctx.request_id);
            return Err(DoorError::Busy {
                resource: text(action, ""),
            });
        }
        Ok(ctx.request_id)
    }
    fn complete<T>(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        id: u64,
        op: u32,
        result: Result<(T, Json), MediaError>,
    ) -> Result<T, DoorError> {
        match result {
            Ok((v, value)) => {
                med_host(&mut self.s, 3, op, 0, 0).unwrap();
                d.deliver_reply(c, id, &Ok(value))?;
                Ok(v)
            }
            Err(err) => {
                let tag = match err {
                    MediaError::Destroyed => 1,
                    MediaError::AlreadyRecording => 2,
                    MediaError::NotRecording => 3,
                    MediaError::InvalidConfig(_) => 4,
                    MediaError::Unavailable(_) => 5,
                };
                let status = med_host(&mut self.s, 4, op, tag, 0).unwrap();
                let code = text(status, "");
                let detail = match &err {
                    MediaError::Unavailable(s) | MediaError::InvalidConfig(s) => s.as_str(),
                    _ => "",
                };
                let debug = format!("{err:?}");
                let mut dst = vec![0; 128 + detail.len() + debug.len()];
                let n = med_message(status, detail.as_bytes(), debug.as_bytes(), &mut dst).unwrap();
                let message = String::from_utf8(dst[..n as usize].to_vec()).unwrap();
                d.deliver_reply(c, id, &Err(code.clone()))?;
                Err(DoorError::Custom { code, message })
            }
        }
    }
    pub fn start_audio_recording(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
    ) -> Result<Json, DoorError> {
        let id = self.admit(d, c, owner, 0, true, 0)?;
        let r = self
            .edge
            .start_audio_recording(
                self.s[0],
                [AudioCodec::Rfc6716Voice, AudioCodec::Aac, AudioCodec::Pcm16]
                    [self.codec[0] as usize],
            )
            .map(|p| {
                self.paths[0] = p;
                (Json::Null, Json::Null)
            });
        self.complete(d, c, id, 0, r)
    }
    pub fn stop_audio_recording(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        now: u64,
    ) -> Result<RecordingOutput, DoorError> {
        let id = self.admit(d, c, owner, 1, false, now)?;
        let r = self.edge.stop_recording(self.s[0]).map(|v| {
            let mut dst = [0; 96];
            let n = med_recording_json(&mut dst, 0, v.duration_ms, v.fragmented_mp4).unwrap();
            (v, serde_json::from_slice(&dst[..n as usize]).unwrap())
        });
        self.complete(d, c, id, 1, r)
    }
    pub fn take_photo(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        fg: bool,
    ) -> Result<Json, DoorError> {
        let id = self.admit(d, c, owner, 2, fg, 0)?;
        let r = self.edge.capture_photo().map(|p| {
            let v = Json::String(match p.file_name().and_then(|s| s.to_str()) {
                Some(s) => text(25, s),
                None => text(24, ""),
            });
            self.paths[1] = p;
            (v.clone(), v)
        });
        self.complete(d, c, id, 2, r)
    }
    pub fn run_canonical_scenario(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Result<Json, DoorError> {
        let mut args = [0; 2];
        let mut photo = Json::Null;
        for step in 0.. {
            match med_scenario(step, &mut args).unwrap() {
                0 => self.set_clock(args[1]),
                1 => {
                    self.start_audio_recording(d, c, args[0])?;
                }
                2 => {
                    self.stop_audio_recording(d, c, args[0], args[1])?;
                }
                3 => photo = self.take_photo(d, c, args[0], true)?,
                4 => {
                    self.destroy(d, c);
                    return Ok(photo);
                }
                _ => unreachable!(),
            }
        }
        unreachable!()
    }
}
