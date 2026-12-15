use serde_json::Value;
#[cfg(test)]
use std::collections::BTreeMap;
use std::{fs, path::Path};
include!(concat!(env!("AH_WORK"), "/value.rs"));

pub(super) mod k {
    include!(concat!(env!("AH_WORK"), "/abi/haptic.rs"));
}
#[allow(dead_code)]
mod confined {
    include!(concat!(env!("AH_WORK"), "/confined.rs"));
}

pub(super) fn frame(mut f: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> Vec<u8> {
    let mut dst = vec![0; 512];
    let mut n = f(&mut dst).unwrap();
    if n < 0 {
        dst.resize((-n).try_into().unwrap(), 0);
        n = f(&mut dst).unwrap();
    }
    assert!(n > 0 && n <= dst.len() as i64);
    dst.truncate(n as usize);
    dst
}
pub(super) fn take<'a>(s: &mut &'a [u8]) -> &'a [u8] {
    let n = u32::from_le_bytes(s[..4].try_into().unwrap()) as usize;
    let (part, tail) = s[4..].split_at(n);
    *s = tail;
    part
}
fn blob(data: &mut Vec<u8>, bytes: &[u8]) {
    data.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    data.extend(bytes);
}
fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

// Keep the frame owned by the job. The unchanged tests use only len()
// and indexing. Both borrow this exact frame and never copy a map.
#[derive(Debug)]
struct Cues(Vec<u8>);

#[cfg(test)]
impl Cues {
    fn len(&self) -> usize {
        self.0[1] as usize
    }
}

#[cfg(test)]
#[derive(Debug)]
#[repr(transparent)]
struct CuePath(str);

#[cfg(test)]
impl PartialEq<&str> for CuePath {
    fn eq(&self, other: &&str) -> bool {
        &self.0 == *other
    }
}

#[cfg(test)]
impl std::ops::Index<&str> for Cues {
    type Output = CuePath;
    fn index(&self, name: &str) -> &CuePath {
        let span = k::at_haptics_cue(&self.0, name.as_bytes()).unwrap();
        assert_ne!(span, 0);
        let path = text(&self.0[(span >> 32) as usize..][..span as u32 as usize]);
        // SAFETY: CuePath is transparent over str, with the same metadata
        // and no additional invariant. The result borrows the original frame.
        unsafe { &*(path as *const str as *const CuePath) }
    }
}

#[derive(Debug)]
pub(crate) struct Patterns {
    cues: Cues,
    #[cfg(test)]
    audio: bool,
}
impl Default for Patterns {
    fn default() -> Self {
        Self::from_bytes(frame(|dst| k::at_haptics_select(true, &[], &[], dst)))
    }
}
pub(super) fn action_prefix(
    origin: Option<&super::origin::Origin>,
    inputs: Option<super::CapturedInputs>,
    worker: bool,
) -> &'static str {
    match k::at_haptics_prefix(origin.is_some(), inputs.is_some(), worker).unwrap() {
        0 => "exact_session_",
        1 => inputs.unwrap().prefix(),
        2 => origin.unwrap().view_prefix(),
        3 => "exact_worker_",
        _ => unreachable!(),
    }
}
impl Patterns {
    fn from_bytes(selection: Vec<u8>) -> Self {
        Self {
            #[cfg(test)]
            audio: selection[0] != 0,
            cues: Cues(selection),
        }
    }
    fn read(app: &Path, manifest: &Value) -> Result<Self, String> {
        let (mut cells, mut bytes) = (Vec::new(), Vec::new());
        value_fields(manifest, &mut cells, &mut bytes);
        let mut log = Vec::new();
        loop {
            let reply = frame(|dst| k::at_haptics_for_value(&cells, &bytes, &log, dst));
            match reply[0] {
                0 | 1 => return Ok(Self::from_bytes(reply)),
                2 => return Err(text(&reply[1..]).to_owned()),
                3 => {
                    let path = &reply[5..];
                    let read = confined::join_confined(app, Path::new(text(path)))
                        .and_then(|p| confined::read_no_follow(&p));
                    log.extend(&reply[1..5]);
                    blob(&mut log, path);
                    log.push(read.is_err() as u8);
                    blob(
                        &mut log,
                        &read.unwrap_or_else(|e| e.to_string().into_bytes()),
                    );
                }
                _ => unreachable!(),
            }
        }
    }
    pub(crate) fn for_plan(
        app: &Path,
        manifest: &Value,
        plan: &exact_plan::Plan,
    ) -> Result<Self, String> {
        let patterns = Self::read(app, manifest)?;
        let (mut answered, mut active) = (0, false);
        let mut dst = [0; 160];
        loop {
            let n =
                k::at_haptics_admit(patterns.cues.0[1] as u32, answered, active, &mut dst).unwrap();
            active = match n {
                0 => return Ok(patterns),
                1 => exact_core_plan::haptic_commands_required(plan),
                2 => crate::selection::press_haptics(plan),
                3 => super::swift_hooks::needs_gesture_bridge(plan),
                4 => !super::publication::worlds(manifest)
                    .map_err(|e| e.to_string())?
                    .is_empty(),
                _ => return Err(text(&dst[..n as usize]).to_owned()),
            };
            answered = n as u32;
        }
    }
    pub(super) fn stage(&self, bundle: &Path) -> Result<(), String> {
        let dir = bundle.join("haptics");
        let exists = dir.exists();
        let mut cursor = 0;
        let mut error: Option<String> = None;
        loop {
            let mut job = [0; 6];
            let msg = error.as_deref().unwrap_or_default().as_bytes();
            let mut dst = vec![0; msg.len() + self.cues.0.len() + 64];
            let n = k::at_haptics_stage(
                &self.cues.0,
                cursor,
                exists,
                error.is_some(),
                msg,
                &mut job,
                &mut dst,
            )
            .unwrap();
            assert!(n >= 0);
            let span = |i: usize| &self.cues.0[job[i] as usize..][..job[i + 1] as usize];
            let result = match job[0] {
                0 => return Ok(()),
                1 => fs::remove_dir_all(&dir).map_err(|e| e.to_string()),
                2 => confined::write_file_mode(&bundle.join(text(span(2))), span(4), false)
                    .map_err(|e| e.to_string()),
                3 => return Err(text(&dst[..n as usize]).to_owned()),
                _ => unreachable!(),
            };
            error = result.err();
            if error.is_none() {
                cursor = job[1];
            }
        }
    }
    pub(super) fn link(
        &self,
        actions: Option<&str>,
        native_cues: bool,
        header: &mut String,
        swift: &mut String,
        sources: &mut Vec<std::path::PathBuf>,
    ) {
        let data = frame(|dst| {
            k::at_haptics_link(
                &self.cues.0,
                actions.unwrap_or_default().as_bytes(),
                actions.is_some(),
                native_cues,
                dst,
            )
        });
        let mut parts = text(&data).splitn(3, '\0');
        for name in parts.next().unwrap().lines() {
            sources.push(crate::root().join("apple/haptics").join(name));
        }
        header.push_str(parts.next().unwrap());
        swift.push_str(parts.next().unwrap());
    }
}
pub(super) fn link_press(
    plan: &exact_plan::Plan,
    universal: bool,
    swift: &mut String,
    sources: &mut Vec<std::path::PathBuf>,
) -> bool {
    let data =
        frame(|dst| k::at_haptics_press(universal, crate::selection::press_haptics(plan), dst));
    let (name, body) = text(&data).split_once('\0').unwrap();
    swift.push_str(body);
    if !name.is_empty() {
        sources.push(crate::root().join("apple/haptics").join(name));
    }
    !name.is_empty()
}
