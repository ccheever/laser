use crate::{ast, stamp::StampedProduct, StampError};
use std::{ffi::OsString, fs, path::Path};
pub(crate) struct Staged(tempfile::TempDir);

fn io(err: impl std::fmt::Display) -> StampError {
    StampError::new("stamp.publication", err.to_string())
}
impl Staged {
    pub(crate) fn path(&self) -> &Path {
        self.0.path()
    }
    pub(crate) fn new(out: &Path) -> Result<Self, StampError> {
        let parent = out
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut stage = None;
        let mut state = 0;
        loop {
            let done = match state {
                0 => Ok(()),
                1 => fs::create_dir_all(parent),
                2 => tempfile::Builder::new()
                    .prefix(".exact-ios-stage-")
                    .tempdir_in(parent)
                    .map(|s| stage = Some(s)),
                3 => return Ok(Self(stage.unwrap())),
                _ => unreachable!(),
            };
            state =
                ast::ast_publication(state, done.is_ok(), false, false, false, &[], &[]).unwrap();
            if state == 18 {
                return Err(io(done.unwrap_err()));
            }
        }
    }

    #[cfg(any(target_os = "linux", target_vendor = "apple"))]
    pub(crate) fn publish(self, out: &Path) -> Result<(), StampError> {
        use rustix::fs::{renameat_with, RenameFlags, CWD};
        let mut writer: Option<fs::File> = None;
        let mut permissions = None;
        let mut listing: Option<fs::ReadDir> = None;
        let mut bundle = OsString::new();
        let mut receipt = vec![];
        let mut state = 3;
        loop {
            let mut name = OsString::new();
            let (mut missing, mut directory, mut present) = (false, false, false);
            let result = (|| -> Result<(), StampError> {
                match state {
                    3 => (),
                    4 => writer = Some(fs::File::open(self.path().parent().unwrap()).map_err(io)?),
                    5 => writer.as_ref().unwrap().lock().map_err(io)?,
                    6 => match fs::symlink_metadata(out) {
                        Err(e) => {
                            missing = e.kind() == std::io::ErrorKind::NotFound;
                            return Err(io(e));
                        }
                        Ok(m) => {
                            directory = m.is_dir();
                            permissions = Some(m.permissions());
                        }
                    },
                    7 => {
                        present = fs::read_dir(out)
                            .map_err(io)?
                            .next()
                            .transpose()
                            .map_err(io)?
                            .is_some()
                    }
                    8 => receipt = crate::fs_confined::read_no_follow(&out.join("product.json"))?,
                    9 => {
                        let prior: StampedProduct = serde_json::from_slice(&receipt).map_err(io)?;
                        bundle = prior.bundle.file_name().unwrap_or_default().to_owned();
                    }
                    10 => present = out.join(&bundle).join("exact-cohort.json").is_file(),
                    11 => listing = Some(fs::read_dir(out).map_err(io)?),
                    12 => {
                        if let Some(e) = listing.as_mut().unwrap().next() {
                            name = e.map_err(io)?.file_name();
                            present = true
                        }
                    }
                    13 => {
                        fs::set_permissions(self.path(), permissions.take().unwrap()).map_err(io)?
                    }
                    15 => renameat_with(CWD, self.path(), CWD, out, RenameFlags::NOREPLACE)
                        .map_err(io)?,
                    16 => renameat_with(CWD, self.path(), CWD, out, RenameFlags::EXCHANGE)
                        .map_err(io)?,
                    _ => unreachable!(),
                }
                Ok(())
            })();
            state = ast::ast_publication(
                state,
                result.is_ok(),
                missing,
                directory,
                present,
                name.as_encoded_bytes(),
                bundle.as_encoded_bytes(),
            )
            .unwrap();
            match state{
                17=>return Ok(()),
                18=>return result,
                19=>return Err(io("output must be a directory")),
                20=>return Err(io("missing prior bundle name")),
                21=>return Err(io("choose an empty output directory or a previous iOS stamp")),
                22=>return Err(io(format!("output contains an unrelated entry {name:?}; choose a dedicated output directory"))),
                _=>()
            }
        }
    }
}
