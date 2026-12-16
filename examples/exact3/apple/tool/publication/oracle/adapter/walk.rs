use super::ffi;
use std::{
    ffi::{OsStr, OsString},
    fs,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

struct Stream {
    iter: fs::ReadDir,
    entry: Option<fs::DirEntry>,
    target: PathBuf,
}
impl Stream {
    fn entry(&self) -> &fs::DirEntry {
        self.entry.as_ref().unwrap()
    }
    fn child(&self) -> PathBuf {
        self.target.join(self.entry().file_name())
    }
}
pub fn drive(from: &Path, copy: Option<(&Path, bool)>, swift: bool) -> Result<u64, String> {
    let mut j = [0; 12];
    let mut op = if let Some((_, skip)) = copy {
        ffi::at_resident_copy_dir(&mut j, 0, 1, skip)
    } else {
        ffi::at_publication_walk(&mut j, 0, swift)
    }
    .unwrap();
    let mut levels: Vec<Stream> = vec![];
    let mut absolute = PathBuf::new();
    let mut canonical = PathBuf::new();
    let mut resolved = PathBuf::from("/");
    let mut name = OsString::new();
    let mut failure = None;
    loop {
        match op {
            0 => return Ok(j[9]),
            90=>return Err(failure.unwrap()),
            91=>return Err("cannot copy a directory into itself; choose an output directory outside the source".into()),
            92=>return Err("app input is not UTF-8".into()),
            93=>{
                let p=levels.last().unwrap().entry().path();
                let path=p.strip_prefix(from).map_err(|e|e.to_string())?;
                return Err(format!("prebuilt iOS development host cannot load app-owned Swift `{}`; supply a native development extension or remove that input",path.display()))
            },
            _=>{}
        }
        let depth = j[5] as usize;
        let target = |levels: &[Stream]| {
            if depth == 0 {
                copy.map(|c| c.0.to_owned()).unwrap_or_default()
            } else {
                levels[depth - 1].child()
            }
        };
        let action = (|| -> std::io::Result<u64> {
            match op {
                1 => canonical = fs::canonicalize(from)?,
                2 => {
                    let to = copy.unwrap().0;
                    absolute = if to.is_absolute() {
                        to.to_owned()
                    } else {
                        std::env::current_dir()?.join(to)
                    };
                }
                3 => resolved.push(OsStr::from_bytes(
                    &absolute.as_os_str().as_bytes()[j[7] as usize..j[8] as usize],
                )),
                4 => return Ok(resolved.exists() as u64),
                5 => resolved = fs::canonicalize(&resolved)?,
                6 => {
                    resolved.pop();
                }
                7 => fs::create_dir_all(target(&levels))?,
                8 => {
                    let p = if depth == 0 {
                        from.to_owned()
                    } else {
                        levels[depth - 1].entry().path()
                    };
                    let dir = target(&levels);
                    assert_eq!(levels.len(), depth);
                    levels.push(Stream {
                        iter: fs::read_dir(p)?,
                        entry: None,
                        target: dir,
                    });
                }
                9 => {
                    let level = &mut levels[depth];
                    level.entry = level.iter.next().transpose()?;
                    name = level
                        .entry
                        .as_ref()
                        .map(|e| e.file_name())
                        .unwrap_or_default();
                    return Ok(level.entry.is_some() as u64);
                }
                10 => {
                    let ty = levels[depth].entry().file_type()?;
                    return Ok(ty.is_file() as u64 + 2 * ty.is_dir() as u64);
                }
                11 => return Ok(levels[depth].entry().path().is_symlink() as u64),
                12 => return Ok(levels[depth].entry().path().is_dir() as u64),
                13 => {
                    fs::copy(levels[depth].entry().path(), levels[depth].child())?;
                }
                14 => return Ok(levels[depth].entry().metadata()?.len()),
                15 => {
                    levels.pop().unwrap();
                }
                _ => panic!("invalid directory request {op}"),
            }
            Ok(0)
        })();
        let value = action.unwrap_or_else(|e| {
            failure = Some(e.to_string());
            0
        });
        let serial = j[1];
        op = ffi::at_publication_next(
            &mut j,
            serial,
            op,
            failure.is_some() as u32,
            value,
            name.as_bytes(),
            absolute.as_os_str().as_bytes(),
            canonical.as_os_str().as_bytes(),
            resolved.as_os_str().as_bytes(),
        )
        .unwrap();
    }
}
