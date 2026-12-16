// Scratch bridge. The generated bindings are compiled once in crate::xtc.
use crate::{xtc, Component, Refusal, Result};
#[cfg(unix)]
use std::{
    ffi::OsStr,
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
};
#[cfg(windows)]
use std::{
    ffi::OsString,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::MetadataExt,
    },
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

fn observe() {
    if let Some(path) = std::env::var_os("XTC_CALLS") {
        use io::Write;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        writeln!(
            file,
            "{}",
            std::thread::current().name().unwrap_or("unnamed")
        )
        .unwrap();
    }
}

fn error(tag: u32, kind: u32, target: &[u8], path: &[u8], display: &[u8], data: &[u8]) -> Refusal {
    let render =
        |dst: &mut [u8]| xtc::xtc_diagnostic(tag, kind, target, path, display, data, dst).unwrap();
    let lengths = render(&mut []);
    assert_ne!(lengths, u64::MAX);
    let split = lengths as u32 as usize;
    let mut dst = vec![0; split + (lengths >> 32) as usize];
    assert_eq!(render(&mut dst), lengths);
    let (reason, remedy) = dst.split_at(split);
    let code = match tag {
        90 | 91 => "toolchain.manifest-mismatch",
        _ => "toolchain.payload-invalid",
    };
    Refusal {
        code,
        reason: String::from_utf8(reason.to_vec()).unwrap(),
        remedy: (!remedy.is_empty()).then(|| String::from_utf8(remedy.to_vec()).unwrap()),
    }
}

pub(crate) fn verify(kind: u32, path: &str, b: &[u8]) -> Result<()> {
    let status = xtc::xtc_payload(kind, b, &mut [0; 4]).unwrap();
    observe();
    match status {
        0 => Ok(()),
        _ => Err(error(80, kind, &[], path.as_bytes(), &[], b)),
    }
}
pub fn verify_android_so(bytes: &[u8], path: &str) -> Result<()> {
    verify(5, path, bytes)
}
pub fn verify_ios_binary(bytes: &[u8], path: &str, is_archive: bool) -> Result<()> {
    verify(6 + u32::from(is_archive), path, bytes)
}
pub fn verify_ios_unsigned_binary(bytes: &[u8], path: &str, simulator: bool) -> Result<()> {
    verify(8 + u32::from(simulator), path, bytes)
}
pub fn verify_host_executable(bytes: &[u8], target: &str, path: &str) -> Result<()> {
    let kind = xtc::xtc_host_kind(target.as_bytes()).unwrap();
    if kind == 90 {
        return Err(error(kind, 0, target.as_bytes(), &[], &[], &[]));
    }
    verify(kind, path, bytes)
}

fn put(bytes: &mut Vec<u8>, s: &[u8]) -> u64 {
    let id = bytes.len();
    bytes.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(s);
    id as u64
}

fn get(bytes: &[u8], id: u64) -> &[u8] {
    let at = id as usize;
    let len = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    &bytes[at + 4..at + 4 + len as usize]
}

// On Windows keep the native spelling next to the sortable encoded name.
// K normalizes only the first span after stat. The second one preserves
// even unpaired surrogates for OS calls and full-path diagnostics.
fn put_name(bytes: &mut Vec<u8>, path: &Path) -> u64 {
    let name = path.as_os_str();
    let id = put(bytes, name.as_encoded_bytes());
    #[cfg(windows)]
    put(
        bytes,
        &name
            .encode_wide()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    id
}

fn native_path(root: &Path, bytes: &[u8], id: u64) -> PathBuf {
    if id == 0 {
        return root.to_owned();
    }
    let name = get(bytes, id);
    #[cfg(unix)]
    return root.join(OsStr::from_bytes(name));
    #[cfg(windows)]
    {
        let raw = get(bytes, id + 4 + name.len() as u64);
        let units: Vec<_> = raw
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect();
        root.join(OsString::from_wide(&units))
    }
}

fn perform(
    job: &mut Vec<u64>,
    bytes: &mut Vec<u8>,
    file: &mut Vec<u8>,
    root: &Path,
    dir: &mut Option<fs::ReadDir>,
    reply: &mut [u64; 8],
) -> io::Result<()> {
    *file = Vec::new();
    bytes.truncate(job[7] as usize);
    let path = native_path(root, bytes, job[4]);
    match job[0] {
        1 => job.resize(usize::try_from(job[3]).unwrap(), 0),
        2 => {
            *dir = Some(fs::read_dir(&path)?);
            reply[1] = 1;
        }
        3 => drop(dir.take()),
        4 => {
            let meta = fs::symlink_metadata(&path)?;
            #[cfg(unix)]
            {
                reply[3] = u64::from(meta.mode());
            }
            #[cfg(windows)]
            {
                reply[3] = (1u64 << 32) | u64::from(meta.file_attributes());
            }
            reply[4] = meta.len();
        }
        8 => {
            *file = fs::read(&path)?;
            reply[7] = file.len() as u64;
        }
        12 => {
            if let Some(entry) = dir.as_mut().unwrap().next().transpose()? {
                let path = entry.path();
                reply[7] = put_name(bytes, path.strip_prefix(root).unwrap());
                reply[1] = 1;
            }
        }
        _ => panic!("unknown K request"),
    }
    Ok(())
}

pub fn verify_directory(
    component: Component,
    directory: &Path,
    target: &str,
    strict_host: bool,
) -> Result<()> {
    let mut input = vec![component as u8, u8::from(strict_host)];
    input.extend_from_slice(target.as_bytes());
    let mut bytes = vec![0; 4];
    let mut file = Vec::new();
    let mut job = vec![0; 32];
    let mut reply = [0; 8];
    let mut action = 0;
    let mut dir = None;
    loop {
        let op =
            xtc::xtc_payload_step(action, &input, &mut job, &mut bytes, &reply, &file).unwrap();
        assert_eq!(op as u64, job[0]);
        if op == 0 {
            break;
        }
        reply = [0; 8];
        reply[0] = job[1];
        if let Err(e) = perform(
            &mut job, &mut bytes, &mut file, directory, &mut dir, &mut reply,
        ) {
            reply[2] = e.raw_os_error().unwrap_or(-1) as u64;
            reply[7] = put(&mut bytes, e.to_string().as_bytes());
        }
        action = 1;
    }
    assert!(dir.is_none());
    observe();
    if job[10] == 0 {
        return Ok(());
    }
    let name = get(&bytes, job[16]);
    let full = native_path(directory, &bytes, job[16]);
    Err(error(
        job[15] as u32,
        job[25] as u32,
        target.as_bytes(),
        name,
        full.to_string_lossy().as_bytes(),
        if job[15] == 80 {
            &file
        } else {
            get(&bytes, job[17])
        },
    ))
}
