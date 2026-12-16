use crate::Result;
use std::{
    collections::BTreeSet,
    ffi::OsStr,
    fs,
    io::{Read, Write},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

mod native {
    include!(concat!(env!("SEEDS_WORK"), "/abi/seeds.rs"));
}
use native::ffi::*;
#[path = "names.rs"]
pub(crate) mod names;
#[path = "wire.rs"]
mod wire;

#[derive(Clone, Debug)]
pub struct SeedRegistry {
    pub schema_version: u32,
    pub retired_seeds: Vec<String>,
    pub patches: Vec<SeedPatch>,
}
#[derive(Clone, Debug)]
pub struct SeedPatch {
    pub file: String,
    pub seeds: Vec<String>,
    pub infrastructure: bool,
    pub find: String,
    pub replace: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedSelection<'a> {
    All,
    Only(&'a str),
}

fn selection(s: SeedSelection<'_>) -> (&[u8], bool) {
    match s {
        SeedSelection::All => (b"", false),
        SeedSelection::Only(v) => (v.as_bytes(), true),
    }
}

fn number(data: &mut &[u8]) -> u32 {
    let (head, tail) = data.split_at(4);
    *data = tail;
    u32::from_le_bytes(head.try_into().unwrap())
}
fn text(data: &mut &[u8]) -> String {
    let n = number(data) as usize;
    let (head, tail) = data.split_at(n);
    *data = tail;
    String::from_utf8(head.to_vec()).unwrap()
}
pub fn registry() -> SeedRegistry {
    let size = -at_registry(&mut []).unwrap();
    let mut bytes = vec![0; size.try_into().unwrap()];
    assert_eq!(at_registry(&mut bytes).unwrap(), size);
    let data = &mut bytes.as_slice();
    let schema_version = number(data);
    let seeds = number(data);
    let rows = number(data);
    let retired_seeds = (0..seeds).map(|_| text(data)).collect();
    let patches = (0..rows)
        .map(|_| SeedPatch {
            file: text(data),
            seeds: (0..number(data)).map(|_| text(data)).collect(),
            infrastructure: number(data) != 0,
            find: text(data),
            replace: text(data),
        })
        .collect();
    assert!(data.is_empty());
    SeedRegistry {
        schema_version,
        retired_seeds,
        patches,
    }
}
fn failure_text(status: i64) -> String {
    let mut bytes = Vec::new();
    let n = at_seed_failure_text(status, &mut bytes).unwrap();
    assert!(n < 0);
    bytes.resize((-n).try_into().unwrap(), 0);
    assert_eq!(at_seed_failure_text(status, &mut bytes).unwrap(), -n);
    String::from_utf8(bytes).unwrap()
}
fn render(
    cap: usize,
    call: impl Fn(&mut [u8]) -> std::result::Result<i64, LaserError>,
) -> Result<String> {
    let mut dst = vec![0; cap.min(16 * 1024 * 1024)];
    loop {
        let n = match call(&mut dst) {
            Ok(n) => n,
            Err(LaserError::OverflowTrap) => return Err(failure_text(-(1 << 32)).into()),
            Err(trap) => panic!("K seed call trapped: {trap:?}"),
        };
        if n == -(1 << 32) {
            return Err(failure_text(n).into());
        }
        if n < 0 {
            assert!((-n as usize) > dst.len());
            dst.resize(-n as usize, 0);
            continue;
        }
        dst.truncate(n as u32 as usize);
        let answer = String::from_utf8(dst).unwrap();
        return if n >> 32 == 0 {
            Ok(answer)
        } else {
            Err(answer.into())
        };
    }
}
impl SeedRegistry {
    pub fn contains_seed(&self, seed: &str) -> bool {
        if let Some(frame) = wire::wire(self).filter(|_| seed.len() <= u32::MAX as usize) {
            return at_seed_registry_contains_seed(&frame, seed.as_bytes()).unwrap();
        }
        names::paged(
            Some(seed),
            self.retired_seeds.len(),
            |i| &self.retired_seeds[i],
            65536,
        )
        .0
    }
    pub fn files(&self) -> BTreeSet<&str> {
        let Some(data) = wire::wire(self) else {
            return names::paged(None, self.patches.len(), |i| &self.patches[i].file, 65536).1;
        };
        let mut slots = vec![0; self.patches.len()];
        let n = usize::try_from(at_seed_registry_files(&data, &mut slots).unwrap()).unwrap();
        // K has already ordered and deduplicated the file names. Reborrow
        // from the public Rust fields and verify order before insertion.
        let mut names = BTreeSet::new();
        let mut previous = None;
        for &offset in &slots[..n] {
            let name = text(&mut &data[offset as usize..]);
            let borrowed = self
                .patches
                .iter()
                .find(|p| p.file == name)
                .unwrap()
                .file
                .as_str();
            assert!(previous.is_none_or(|p| p < borrowed));
            previous = Some(borrowed);
            assert!(names.insert(borrowed));
        }
        names
    }
    pub fn apply_to_source(
        &self,
        file: &str,
        source: &str,
        s: SeedSelection<'_>,
    ) -> Result<String> {
        let data = wire::wire(self).ok_or_else(|| failure_text(-(1 << 32)))?;
        let (seed, only) = selection(s);
        render(source.len() + 4096, |dst| {
            at_seed_registry_apply_to_source(
                &data,
                file.as_bytes(),
                source.as_bytes(),
                seed,
                only,
                dst,
            )
        })
    }
}
pub fn apply_to_source(file: &str, source: &str, s: SeedSelection<'_>) -> Result<String> {
    let (seed, only) = selection(s);
    render(source.len() + 4096, |dst| {
        at_apply_to_source(file.as_bytes(), source.as_bytes(), seed, only, dst)
    })
}
pub(super) fn emit_release_session_stubs(out: &mut String, emit: bool) {
    out.push_str(&render(0, |dst| at_emit_release_session_stubs(emit, dst)).unwrap())
}
pub(super) fn emit_release_image_stub(out: &mut String, emit: bool) {
    out.push_str(&render(0, |dst| at_emit_release_image_stub(emit, dst)).unwrap())
}

enum Mode {
    File,
    Sources,
    Dev(bool),
}
pub fn stage_file(source: &Path, dir: &Path, s: SeedSelection<'_>) -> Result<PathBuf> {
    let mut paths = [source.to_owned()];
    stage(Mode::File, &mut paths, dir, s)?;
    Ok(paths[0].clone())
}
pub fn stage_sources(paths: &mut [PathBuf], dir: &Path, s: SeedSelection<'_>) -> Result<()> {
    stage(Mode::Sources, paths, dir, s)
}
pub fn stage_development_sources(
    development: bool,
    paths: &mut [PathBuf],
    dir: &Path,
) -> Result<()> {
    stage(Mode::Dev(development), paths, dir, SeedSelection::All)
}
fn path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}
fn stage(mode: Mode, paths: &mut [PathBuf], dir: &Path, s: SeedSelection<'_>) -> Result<()> {
    let (seed, only) = selection(s);
    let dir = dir.as_os_str().as_bytes();
    let mut job = [0u64; 24];
    job[0] = 1;
    job[7] = paths.len() as u64;
    let mut done = [0u64; 8];
    let (mut clean, mut bytes, mut target) = (Vec::new(), Vec::new(), Vec::new());
    let mut handle = None;
    let mut failure = String::new();
    loop {
        let i = job[6] as usize;
        let src = paths
            .get(i)
            .map(|p| p.as_os_str().as_bytes())
            .unwrap_or_default();
        let op = match mode {
            Mode::File => at_stage_file(
                src,
                dir,
                &clean,
                seed,
                only,
                &done,
                &mut job,
                &mut bytes,
                &mut target,
            ),
            Mode::Sources => at_stage_sources(
                src,
                dir,
                &clean,
                seed,
                only,
                &done,
                &mut job,
                &mut bytes,
                &mut target,
            ),
            Mode::Dev(dev) => at_stage_development_sources(
                dev,
                src,
                dir,
                &clean,
                &done,
                &mut job,
                &mut bytes,
                &mut target,
            ),
        }
        .map_err(|err| match err {
            LaserError::OverflowTrap => failure_text(-5),
            other => panic!("K stage trapped: {other:?}"),
        })?;
        match op {
            0 => {
                if job[6] as usize == i {
                    return Ok(());
                }
                if job[8] != 0 {
                    paths[i] = path(&target[..job[20] as usize]).to_owned()
                }
                if job[7] == 0 {
                    return Ok(());
                }
                continue;
            }
            -1 => return Err(failure.into()),
            -2 => {
                return Err(String::from_utf8(bytes[..job[18] as usize].to_vec())
                    .unwrap()
                    .into())
            }
            n if n < 0 => return Err(failure_text(n).into()),
            _ => {}
        }
        let start = job[14] as usize;
        let count = job[15] as usize;
        let arg = job[13];
        done = [job[9], job[10], job[11], job[12], 0, 0, arg, 0];
        let result = match op {
            1 => {
                let buffer = match arg {
                    1 => &mut clean,
                    2 => &mut bytes,
                    3 => &mut target,
                    _ => unreachable!(),
                };
                assert!(
                    count > buffer.len(),
                    "K requested a resize without progress"
                );
                buffer.resize(count, 0);
                Ok(0)
            }
            2 => {
                let f = if job[16] == 0 {
                    fs::File::open(path(src))
                } else {
                    fs::File::create(path(&target[..count]))
                };
                f.map(|f| {
                    handle = Some(f);
                    0
                })
            }
            3 => {
                drop(handle.take());
                Ok(0)
            }
            4 => fs::metadata(path(&target[..count])).map(|m| usize::from(m.is_dir())),
            6 => fs::create_dir(path(&target[..count])).map(|_| 0),
            8 if arg == 4 => handle.as_mut().unwrap().read(&mut [0; 1]),
            8 => handle
                .as_mut()
                .unwrap()
                .read(&mut clean[start..start + count]),
            12 => handle.as_mut().unwrap().write(&bytes[start..start + count]),
            _ => unreachable!(),
        };
        match result {
            Ok(n) => {
                done[4] = n as u64;
                done[7] = n as u64;
            }
            Err(e) => {
                if op != 4 {
                    failure = e.to_string();
                }
                done[4] = u64::MAX;
                done[5] = e.raw_os_error().unwrap_or(-1) as u64;
            }
        }
    }
}
#[cfg(test)]
#[path = "seed_patches_tests.rs"]
mod tests;
