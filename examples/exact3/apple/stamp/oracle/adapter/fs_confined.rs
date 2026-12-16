use crate::{ast, StampError};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{OpenOptionsExt, PermissionsExt},
    },
    path::{Path, PathBuf},
};

fn error(code: u32, path: &Path, op: &str, why: &str) -> StampError {
    let index = ast::ast_io_kind(code).unwrap();
    let kind = crate::manifest_impact::AST_IO_CODES[index as usize];
    let path = path.to_string_lossy();
    let mut dst = vec![0; path.len() + op.len() + why.len() + 128];
    let n = ast::ast_io_message(
        code,
        op.as_bytes(),
        path.as_bytes(),
        why.as_bytes(),
        &mut dst,
    )
    .unwrap();
    dst.truncate(n.try_into().unwrap());
    StampError::new(kind, String::from_utf8(dst).unwrap())
}
fn io(op: &str, path: &Path, err: impl std::fmt::Display) -> StampError {
    error(94, path, op, &err.to_string())
}
pub fn clean_relative(rel: &str) -> Result<PathBuf, StampError> {
    let mut buf = vec![0; rel.len()];
    match ast::ast_clean(rel.as_bytes(), &mut buf).unwrap() {
        -1 => Err(error(98, Path::new(rel), "", "")),
        -2 => Err(error(99, Path::new(rel), "", "")),
        n => Ok(std::ffi::OsStr::from_bytes(&buf[..usize::try_from(n).unwrap()]).into()),
    }
}
pub fn join_confined(root: &Path, rel: &Path) -> Result<PathBuf, StampError> {
    let mut cur = root.to_path_buf();
    let s = rel.as_os_str().as_bytes();
    let (mut pos, mut link) = (0, false);
    loop {
        match ast::ast_prefix(s, pos, link).unwrap() {
            0 => return Ok(cur),
            1 => return Err(error(97, rel, "", "")),
            2 => return Err(error(91, &cur, "", "")),
            span => {
                pos = (span >> 32) as u32;
                cur.push(std::ffi::OsStr::from_bytes(
                    &s[span as u32 as usize..pos as usize],
                ));
                link = fs::symlink_metadata(&cur).is_ok_and(|m| m.file_type().is_symlink());
            }
        }
    }
}

fn transfer(path: &Path, data: Option<&[u8]>, exec: bool) -> Result<Vec<u8>, StampError> {
    let mut handle: Option<File> = None;
    let mut bytes = vec![];
    let mut next = ast::ast_io(
        0,
        data.is_some(),
        path.parent().is_some(),
        true,
        false,
        false,
        exec,
    )
    .unwrap();
    loop {
        let mut target = path;
        let mut meta = None;
        let action = next as u32;
        let (op, answer) = match action {
            0 => return Ok(bytes),
            1 | 5 => ("stat", fs::symlink_metadata(path).map(|m| meta = Some(m))),
            2 => (
                "open",
                OpenOptions::new()
                    .read(true)
                    .custom_flags(libc::O_NOFOLLOW)
                    .open(path)
                    .map(|f| handle = Some(f)),
            ),
            3 => (
                "read",
                handle.as_mut().unwrap().read_to_end(&mut bytes).map(drop),
            ),
            4 => {
                target = path.parent().unwrap();
                ("mkdir", fs::create_dir_all(target))
            }
            6 => ("create", File::create(path).map(|f| handle = Some(f))),
            7 => ("write", handle.as_mut().unwrap().write_all(data.unwrap())),
            8 => (
                "chmod",
                fs::set_permissions(path, fs::Permissions::from_mode((next >> 32) as u32)),
            ),
            _ => unreachable!(),
        };
        next = ast::ast_io(
            action,
            data.is_some(),
            false,
            answer.is_ok(),
            meta.as_ref().is_some_and(|m| m.file_type().is_symlink()),
            meta.as_ref().is_some_and(|m| m.is_file()),
            exec,
        )
        .unwrap();
        match next {
            94 => return Err(io(op, target, answer.unwrap_err())),
            91..=93 => return Err(error(next as u32, path, "", "")),
            _ => (),
        }
    }
}
pub fn read_no_follow(path: &Path) -> Result<Vec<u8>, StampError> {
    transfer(path, None, false)
}
pub fn write_file_mode(path: &Path, bytes: &[u8], exec: bool) -> Result<(), StampError> {
    transfer(path, Some(bytes), exec).map(drop)
}

pub(crate) fn ordered<T>(values: Vec<T>, key: impl Fn(&T) -> Vec<u8>) -> Vec<T> {
    ordered_with(values, key, ast::ast_sort_for_resources)
}

fn ordered_with<T>(
    values: Vec<T>,
    key: impl Fn(&T) -> Vec<u8>,
    sort: fn(&[u8], &[u32], &mut [u32], &mut [u32]) -> Result<bool, ast::LaserError>,
) -> Vec<T> {
    let mut ends = vec![0];
    let mut data = vec![];
    for x in &values {
        data.extend(key(x));
        ends.push(data.len().try_into().unwrap());
    }
    let mut ids = vec![0; values.len()];
    assert!(sort(&data, &ends, &mut ids, &mut vec![0; values.len()]).unwrap());
    let mut rows: Vec<_> = values.into_iter().map(Some).collect();
    ids.into_iter()
        .map(|i| rows[i as usize].take().unwrap())
        .collect()
}
pub(crate) fn sorted_entries(dir: &Path) -> Result<Vec<fs::DirEntry>, StampError> {
    let entries = fs::read_dir(dir)
        .map_err(|e| io("read_dir", dir, e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| io("entry", dir, e))?;
    Ok(ordered_with(
        entries,
        |e: &fs::DirEntry| e.file_name().as_bytes().to_vec(),
        ast::ast_sort_for_entries,
    ))
}

type Sizes = Vec<(String, u64)>;
fn walk(root: &Path, to: Option<&Path>, forbid: bool) -> Result<Sizes, StampError> {
    let mut stack: Vec<(PathBuf, std::vec::IntoIter<fs::DirEntry>)> = vec![];
    let mut src = root.to_path_buf();
    let mut dst = to.unwrap_or(Path::new("")).to_path_buf();
    let mut entry = None;
    let mut files = vec![];
    let mut bytes = vec![];
    let mut size = 0;
    let copy = to.is_some();
    let mut next =
        ast::ast_walk(0, copy, forbid, true, false, false, false, false, &[], 0).unwrap();
    loop {
        let action = next & 255;
        let mut name = std::ffi::OsString::new();
        let mut kind = None;
        let mut more = false;
        let mut mode = 0;
        let mut ok = true;
        if action == 0 {
            return Ok(files);
        }
        let result = (|| -> Result<(), StampError> {
            match action {
                1 => {
                    kind = Some(
                        fs::symlink_metadata(&src)
                            .map_err(|e| io("stat", &src, e))?
                            .file_type(),
                    )
                }
                2 => fs::create_dir_all(&dst).map_err(|e| io("mkdir", &dst, e))?,
                3 => stack.push((dst.clone(), sorted_entries(&src)?.into_iter())),
                4 => {
                    let (dir, it) = stack.last_mut().unwrap();
                    entry = it.next();
                    more = entry.is_some();
                    if let Some(e) = &entry {
                        name = e.file_name();
                        src = e.path();
                        dst = dir.join(&name);
                    }
                }
                5 => {
                    kind = Some(
                        entry
                            .as_ref()
                            .unwrap()
                            .file_type()
                            .map_err(|e| io("type", &src, e))?,
                    )
                }
                12 => {
                    let m = fs::symlink_metadata(&src).map_err(|e| io("stat", &src, e))?;
                    kind = Some(m.file_type());
                    size = m.len();
                }
                6 => (),
                7 => bytes = read_no_follow(&src)?,
                8 => match fs::symlink_metadata(&src) {
                    Ok(m) => mode = m.permissions().mode(),
                    Err(_) => ok = false,
                },
                9 => write_file_mode(&dst, &bytes, next >> 8 != 0)?,
                10 => {
                    let mut s = src
                        .strip_prefix(root)
                        .map_err(|e| io("strip", &src, e))?
                        .to_string_lossy()
                        .into_owned()
                        .into_bytes();
                    assert!(ast::ast_slashes(&mut s).unwrap());
                    files.push((String::from_utf8(s).unwrap(), size));
                }
                11 => {
                    stack.pop();
                    more = !stack.is_empty();
                }
                91 | 95 | 96 => return Err(error(action, &src, "", "")),
                _ => unreachable!(),
            }
            Ok(())
        })();
        ok &= result.is_ok();
        next = ast::ast_walk(
            action,
            copy,
            forbid,
            ok,
            more,
            kind.is_some_and(|k| k.is_symlink()),
            kind.is_some_and(|k| k.is_dir()),
            kind.is_some_and(|k| k.is_file()),
            name.as_bytes(),
            mode,
        )
        .unwrap();
        if next == 94 {
            return Err(result.unwrap_err());
        }
    }
}
pub fn copy_dir_confined(
    from: &Path,
    to: &Path,
    forbid_code_signature: bool,
) -> Result<(), StampError> {
    walk(from, Some(to), forbid_code_signature).map(drop)
}
pub fn dir_bytes(dir: &Path) -> Result<(u64, Sizes), StampError> {
    let rows = ordered_with(
        walk(dir, None, false)?,
        |r| r.0.as_bytes().to_vec(),
        ast::ast_sort_paths,
    );
    Ok((
        ast::ast_sizes(&rows.iter().map(|r| r.1).collect::<Vec<_>>()).unwrap(),
        rows,
    ))
}
