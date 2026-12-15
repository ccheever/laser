use super::io_refusal;
use exact_store_api::{Refusal, StoreKind};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

fn ty(t: fs::FileType) -> u32 {
    if t.is_file() {
        6
    } else if t.is_dir() {
        7
    } else {
        8
    }
}

pub(super) fn before_sqlite(dir: &Path) -> Result<(), Refusal> {
    let mut root = dir.to_owned();
    let mut outer = None;
    let mut inner = None;
    let mut entry = None;
    let mut path = root.clone();
    let mut file = None;
    let mut last = None;
    let mut s = [0u32; 6];
    let mut op = sq_k::sq_kind(&mut s, 0, &[]).unwrap();
    loop {
        let mut data = Vec::new();
        match op {
            0 => return Ok(()),
            1 | 2 => {
                return Err(Refusal::DifferentStoreKind {
                    found: if op == 1 {
                        StoreKind::NumberedFiles
                    } else {
                        StoreKind::NativeFileDirectory
                    },
                })
            }
            3 => return Err(io_refusal(last.unwrap())),
            _ => (),
        }
        let result = (|| -> io::Result<u32> {
            if !matches!(op, 18..=21) {
                file = None;
            }
            if s[2] == 0 {
                inner = None;
            }
            match op {
                10 | 11 => {
                    if op == 11 {
                        let Some(name) = dir.file_name() else {
                            return Err(io::ErrorKind::NotFound.into());
                        };
                        let mut name = name.to_owned();
                        name.push(".stage");
                        root = dir.with_file_name(name);
                    }
                    outer = Some(fs::read_dir(&root)?);
                }
                12 | 15 => {
                    let it = if op == 12 { &mut outer } else { &mut inner };
                    let Some(e) = it.as_mut().unwrap().next().transpose()? else {
                        return Ok(5);
                    };
                    path = e.path();
                    data = e.file_name().as_encoded_bytes().to_vec();
                    entry = Some(e);
                }
                13 => {
                    path = root.join(["selector", "0", "1", "selector.stage"][s[4] as usize - 1]);
                    return Ok(ty(fs::symlink_metadata(&path)?.file_type()));
                }
                14 => inner = Some(fs::read_dir(&path)?),
                16 => return Ok(ty(entry.as_ref().unwrap().file_type()?)),
                17 => file = Some(File::open(&path)?),
                18 => {
                    file.as_mut()
                        .unwrap()
                        .seek(SeekFrom::Start(u64::from(s[5]) * 4096))?;
                }
                19..=21 => {
                    data.resize([16, 64, 1][op as usize - 19], 0);
                    file.as_mut().unwrap().read_exact(&mut data)?;
                }
                _ => unreachable!(),
            }
            Ok(0)
        })();
        let status = result.unwrap_or_else(|e| {
            let code = match e.kind() {
                io::ErrorKind::NotFound => 1,
                io::ErrorKind::NotADirectory => 2,
                io::ErrorKind::PermissionDenied => 3,
                io::ErrorKind::UnexpectedEof if (19..=21).contains(&op) => 5,
                _ => 4,
            };
            last = Some(e);
            code
        });
        op = sq_k::sq_kind(&mut s, status, &data).unwrap();
    }
}
