use crate::{xtc, Refusal, Result};
use std::{
    ffi::OsStr,
    fs,
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
};

fn raw(path: &Path) -> &[u8] {
    path.as_os_str().as_bytes()
}
fn path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}
fn refused(tag: u64, os: String) -> Refusal {
    let code = match tag {
        2 | 4 => "toolchain.cache-invalid",
        6 => "toolchain.origin-invalid",
        7 => "toolchain.directory-overlap",
        8 => "toolchain.origin-unchecked",
        9 => "toolchain.directory-changed",
        _ => "toolchain.io",
    };
    if tag == 1 {
        return Refusal::new(code, os);
    }
    let mut buf = vec![0; xtc::xtc_resolve_reason(tag, &mut []).unwrap() as usize];
    xtc::xtc_resolve_reason(tag, &mut buf).unwrap();
    Refusal::new(code, String::from_utf8(buf).unwrap())
}
pub(crate) fn resolve(input: &Path) -> Result<(PathBuf, PathBuf)> {
    let mut absolute = PathBuf::new();
    let mut canonical = PathBuf::new();
    let mut out = Vec::new();
    let mut status = String::new();
    let mut j = [0; 6];
    let mut r = [0; 3];
    let mut action = 0;
    loop {
        let op = xtc::xtc_resolve_step(
            action,
            raw(&absolute),
            raw(&canonical),
            &mut j,
            &mut out,
            &r,
        )
        .unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        r = [j[1], 0, 0];
        let prefix = path(&raw(&absolute)[..j[3] as usize]);
        let result = (|| -> std::io::Result<Option<PathBuf>> {
            match op {
                1 => return std::path::absolute(input).map(Some),
                2 => canonical = fs::canonicalize(prefix)?,
                3 => {
                    fs::symlink_metadata(prefix)?;
                }
                4 => r[2] = fs::metadata(&canonical)?.mode() as u64,
                5 => out.resize(j[4] as usize, 0),
                _ => panic!("unknown resolve request {op}"),
            }
            Ok(None)
        })();
        match result {
            Ok(Some(value)) => absolute = value,
            Ok(None) => {}
            Err(e) => {
                r[1] = e.raw_os_error().unwrap_or(-1) as u64;
                status = e.to_string();
            }
        }
    }
    if j[2] != 0 {
        return Err(refused(j[2], status));
    }
    Ok((path(&out[..j[5] as usize]).to_owned(), canonical))
}

pub(crate) fn entered(input: &Path) -> Result<Vec<(u64, u64)>> {
    Ok(entered_words(input)?.chunks_exact(2).map(|p| (p[0],p[1])).collect())
}
fn entered_words(input: &Path) -> Result<Vec<u64>> {
    let mut source = input.to_owned();
    let mut at = vec![];
    let mut stack = vec![];
    let mut ids = vec![];
    let mut j = [0; 12];
    let mut r = [0; 4];
    let mut status = String::new();
    let mut action = 0;
    loop {
        let op = xtc::xtc_entered_step(
            action,
            raw(&source),
            &mut j,
            &mut at,
            &mut stack,
            &mut ids,
            &r,
        )
        .unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        r = [j[1], 0, 0, 0];
        let result = (|| -> std::io::Result<()> {
            match op {
                1 => {
                    for (buf, n) in [(&mut at, j[8]), (&mut stack, j[9])] {
                        if buf.len() < (n as usize) {
                            buf.resize(n as usize, 0);
                        }
                    }
                    if ids.len() < (j[10] as usize) {
                        ids.resize(j[10] as usize, 0);
                    }
                }
                2 => {
                    let m = fs::metadata(path(&at[..j[3] as usize]))?;
                    r[2] = m.dev();
                    r[3] = m.ino();
                }
                3 => source = fs::read_link(path(&at[..j[7] as usize]))?,
                _ => panic!("unknown entered request {op}"),
            }
            Ok(())
        })();
        if let Err(e) = result {
            r[1] = e.raw_os_error().unwrap_or(-1) as u64;
            status = e.to_string();
        }
    }
    if j[2] != 0 {
        return Err(refused(j[2], status));
    }
    ids.truncate(j[5] as usize);
    Ok(ids)
}

// Capacity belongs to the host. K alone publishes resolved rows and
// maps a checked ordinal to the original path bytes and identity.
#[derive(Default)]
pub(crate) struct Locations {
    header: [u32; 2],
    bytes: Vec<u8>,
    ends: Vec<u32>,
    pub(crate) seen: Vec<u64>,
}
impl Locations {
    pub(crate) fn push(&mut self, value: &Path, present: bool, dev: u64, ino: u64) {
        let data = raw(value);
        self.bytes.resize(self.bytes.len() + data.len(), 0);
        self.ends.push(0);
        self.seen.extend([0; 3]);
        assert!(xtc::xtc_place_add(
            &mut self.header, &mut self.bytes, &mut self.ends, &mut self.seen,
            data, present, dev, ino,
        ).unwrap());
    }

    pub(crate) fn path(&self, index: usize) -> &Path {
        let mut span = [0; 2];
        let id = xtc::xtc_place_get(
            &self.header, &self.ends, &self.seen, index as u64, &mut span,
        ).unwrap();
        assert_ne!(id, u32::MAX);
        path(&self.bytes[span[0] as usize..span[1] as usize])
    }
}

fn io_error(e: std::io::Error) -> Refusal {
    Refusal::new("toolchain.io", e)
}
pub(crate) fn separate(dirs: &[&Path], nested: Option<(usize, usize)>) -> Result<Locations> {
    let mut locations = Locations::default();
    let mut rows = Vec::new();
    let mut pairs = Vec::new();
    let mut spelling = Path::new("");
    let mut resolved = PathBuf::new();
    let mut existing = PathBuf::new();
    let mut absolute = PathBuf::new();
    let mut way = vec![];
    let mut line = vec![];
    let mut own = None;
    let mut j = [0; 7];
    let mut r = [0; 2];
    let mut action = 0;
    loop {
        let op = xtc::xtc_place_step(
            action,
            dirs.len() as u64,
            raw(spelling),
            raw(&resolved),
            raw(&existing),
            &mut j,
            &r,
        )
        .unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        r = [j[1], 0];
        match op {
            1 => spelling = dirs[j[3] as usize],
            2 => (resolved, existing) = resolve(spelling)?,
            3 => absolute = std::path::absolute(spelling).map_err(io_error)?,
            4 => way = entered_words(&absolute)?,
            5 => {
                own = match fs::metadata(&existing) {
                    Ok(m) => Some((m.dev(), m.ino())),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                    Err(e) => return Err(io_error(e)),
                };
                r[1] = own.is_some() as u64;
            }
            6 => line = entered_words(&existing)?,
            7 => {
                let (d, i) = own.unwrap_or_default();
                let start = pairs.len();
                pairs.resize(start + line.len() + way.len(), 0);
                let mut row = [0; 8];
                assert!(xtc::xtc_place_chain(j[5] != 0, d, i, start.try_into().unwrap(),
                    &line, &way, &mut row, &mut pairs[start..]).unwrap());
                rows.extend(row);
                locations.push(&resolved, j[5] != 0, d, i);
            }
            8 => {
                let (a, b) = nested.unwrap_or((usize::MAX, usize::MAX));
                r[1] = xtc::xtc_local_overlap(
                    &rows,
                    &pairs,
                    u32::try_from(a).unwrap_or(u32::MAX),
                    u32::try_from(b).unwrap_or(u32::MAX),
                )
                .unwrap();
            }
            _ => panic!("unknown separate operation {op}"),
        }
    }
    if j[2] != 0 {
        return Err(refused(j[2], String::new()));
    }
    Ok(locations)
}
pub(crate) fn apart(origin: &str, at: [&Path; 2], app: &Path, warm: bool) -> Result<[PathBuf; 2]> {
    let mut first = PathBuf::from(origin);
    let mut failure = None;
    let mut places = Locations::default();
    let mut j = [0; 14];
    let mut r = [0; 2];
    let mut action = 0;
    loop {
        let op = xtc::xtc_apart_step(action, origin.as_bytes(), warm, &mut j, &r).unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        r = [j[1], 0];
        match op {
            1 => match fs::canonicalize(&first) {
                Ok(v) => first = v,
                Err(_) => r[1] = 1,
            },
            2 => {
                let inputs = [first.as_path(), at[0], at[1], app];
                let dirs = [j[5],j[6],j[7]].map(|n| inputs[n as usize]);
                let outer = j[9] as usize;
                let nested = (outer != 0).then(|| (outer, outer - 1));
                match separate(&dirs[..j[8] as usize], nested) {
                    Ok(v) => places = v,
                    Err(e) => {
                        if j[10] == 0 { failure = Some((j[1], e)); }
                        r[1] = 1;
                    }
                }
            }
            _ => panic!("unknown apart operation {op}"),
        }
    }
    if j[10] != 0 {
        let (ticket, error) = failure.unwrap();
        assert_eq!(ticket, j[10]);
        return Err(error);
    }
    if j[2] != 0 {
        return Err(refused(j[2], String::new()));
    }
    Ok([
        [first, places.path(0).to_owned()][j[3] as usize].clone(),
        places.path(j[11] as usize).to_owned(),
    ])
}

pub(crate) fn recheck(places: &Locations, held: Option<(usize, &fs::File)>) -> Result<()> {
    let seen = match held {
        Some((i, _)) => &places.seen[3*i..3*i+3],
        None => places.seen.as_slice(),
    };
    let mut j = [0; 5];
    let mut r = [0; 4];
    let mut action = 0;
    loop {
        let op = xtc::xtc_recheck_step(action, held.is_some(), seen, &mut j, &r).unwrap();
        let result = match op {
            0 => break,
            1 => fs::metadata(places.path(j[3] as usize)),
            2 => held.unwrap().1.metadata(),
            _ => panic!("bad recheck request {op}"),
        };
        action = 1;
        r = match result {
            Ok(m) => [j[1], 1, m.dev(), m.ino()],
            Err(_) => [j[1], 0, 0, 0],
        };
    }
    match j[2] {
        0 => Ok(()),
        9 => Err(refused(9, String::new())),
        _ => panic!("bad recheck outcome"),
    }
}
