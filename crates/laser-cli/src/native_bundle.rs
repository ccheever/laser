//! @ref LLP 0046.023#revision — stage a complete native build beside
//! its fresh destination. Failed proofs or tools publish nothing.
use laser_emit_c::{LASER_RT_H, cc_driver};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(crate) struct Stage(pub(crate) PathBuf);

impl Stage {
    pub(crate) fn create(parent: &Path) -> Result<Self, String> {
        for id in 0..1000 {
            let temp = parent.join(format!(".laser-inline-{}-{id}", std::process::id()));
            match fs::create_dir(&temp) {
                Ok(()) => return Ok(Self(temp)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(io(e)),
            }
        }
        Err("could not allocate a staging directory".into())
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn io(e: std::io::Error) -> String {
    e.to_string()
}

pub(crate) fn write(path: &Path, bytes: &str) -> Result<(), String> {
    fs::File::create_new(path)
        .and_then(|mut f| f.write_all(bytes.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) struct Bundle {
    stage: Stage,
    pub out: PathBuf,
    destination: PathBuf,
    pub archive: PathBuf,
}

impl Bundle {
    pub fn new(dir: Option<&Path>, archive: Option<&Path>) -> Result<Self, String> {
        let dir = dir.ok_or("expected --emit-abi DIR")?;
        let archive =
            archive.ok_or("use --static-lib DIR/libNAME.a inside a new --emit-abi DIR")?;
        if dir.file_name().is_none()
            || archive.parent() != Some(dir)
            || archive.extension().is_none_or(|ext| ext != "a")
        {
            return Err("expected --static-lib DIR/libNAME.a inside --emit-abi DIR".into());
        }
        if dir.is_symlink() || dir.try_exists().map_err(io)? {
            return Err("this build needs a new --emit-abi directory".into());
        }
        let parent = dir
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent).map_err(io)?;
        let parent = fs::canonicalize(parent).map_err(io)?;
        let destination = parent.join(dir.file_name().unwrap());
        let stage = Stage::create(&parent)?;
        let out = stage.0.join("bundle");
        fs::create_dir(&out).map_err(io)?;
        write(&out.join("laser_rt.h"), LASER_RT_H)?;

        let archive = out.join(archive.file_name().unwrap());
        Ok(Self {
            stage,
            out,
            destination,
            archive,
        })
    }
    pub fn temp(&self, file: &str) -> PathBuf {
        self.stage.0.join(file)
    }
    pub fn pack(&self, objects: &[PathBuf]) -> Result<(), String> {
        let dest = &self.archive;
        let result = cc_driver::native_archive(dest)
            .args(objects)
            .output()
            .map_err(io)?;
        if !result.status.success() || !dest.is_file() {
            return Err(format!(
                "archive failed: {}",
                String::from_utf8_lossy(&result.stderr)
            ));
        }

        Ok(())
    }
    pub fn publish(self) -> Result<(), String> {
        publish(&self.out, &self.destination).map_err(io)
    }
}
// std::fs::rename can replace an empty directory created after validation.
// The native build hosts offer an atomic exclusive directory rename.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn publish(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::ffi::{CString, c_char, c_int, c_uint};
    use std::os::unix::ffi::OsStrExt;
    let path = |p: &Path| CString::new(p.as_os_str().as_bytes());
    let (a, b) = (path(from)?, path(to)?);
    #[cfg(target_os = "macos")]
    let rc = {
        unsafe extern "C" {
            fn renamex_np(old: *const c_char, new: *const c_char, flags: c_uint) -> c_int;
        }
        const RENAME_EXCL: c_uint = 4;
        // SAFETY: both C strings remain terminated and live for the call.
        unsafe { renamex_np(a.as_ptr(), b.as_ptr(), RENAME_EXCL) }
    };
    #[cfg(target_os = "linux")]
    let rc = {
        unsafe extern "C" {
            fn renameat2(
                olddir: c_int,
                old: *const c_char,
                newdir: c_int,
                new: *const c_char,
                flags: c_uint,
            ) -> c_int;
        }
        const RENAME_NOREPLACE: c_uint = 1;
        const AT_FDCWD: c_int = -100;
        // SAFETY: both C strings remain terminated and live for the call.
        unsafe { renameat2(AT_FDCWD, a.as_ptr(), AT_FDCWD, b.as_ptr(), RENAME_NOREPLACE) }
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn publish(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.try_exists()? {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(from, to)
}

#[test]
fn do_not_replace_a_directory_created_during_compilation() {
    let stage = Stage::create(&std::env::temp_dir()).unwrap();
    let src = stage.0.join("bundle");
    let dest = stage.0.join("output");
    fs::create_dir(&src).unwrap();
    fs::create_dir(&dest).unwrap();
    assert!(publish(&src, &dest).is_err());
    assert!(src.is_dir() && dest.is_dir());
}
