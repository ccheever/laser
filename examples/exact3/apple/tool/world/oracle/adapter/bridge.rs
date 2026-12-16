#![allow(dead_code, unused_imports)]
include!("bindings.rs");
use crate::Result;
use std::path::{Path, PathBuf};

pub fn frame<I: IntoIterator<Item = impl AsRef<[u8]>>>(items: I) -> Vec<u8> {
    let mut bytes = vec![];
    for item in items {
        let s = item.as_ref();
        bytes.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        bytes.extend(s);
    }
    bytes
}
pub fn frames(mut data: &[u8]) -> Vec<&[u8]> {
    let mut result = vec![];
    while !data.is_empty() {
        let (len, rest) = data.split_at(4);
        let (value, tail) = rest.split_at(u32::from_le_bytes(len.try_into().unwrap()) as usize);
        result.push(value);
        data = tail;
    }
    result
}
pub fn strings(data: &[u8]) -> Vec<String> {
    frames(data)
        .into_iter()
        .map(|s| str::from_utf8(s).unwrap().to_owned())
        .collect()
}
pub fn as_text(data: Vec<u8>) -> String {
    String::from_utf8(data).unwrap()
}
pub fn bytes(
    mut f: impl FnMut(&mut [u8]) -> std::result::Result<i64, LaserError>,
) -> Result<Vec<u8>> {
    let mut out = vec![0; 256];
    loop {
        let n = f(&mut out).map_err(|e| format!("world K trap {e:?}"))?;
        if n == -4294967296 {
            return Err("invalid world K input or workspace".into());
        }
        if n < 0 {
            assert!((-n) as usize > out.len());
            out.resize((-n) as usize, 0);
            continue;
        }
        out.truncate(n as u32 as usize);
        if n >> 32 != 0 {
            return Err(as_text(out).into());
        }
        return Ok(out);
    }
}
pub fn tape(
    size: usize,
    mut f: impl FnMut(&mut [u32], &mut [u8], &mut [u8]) -> std::result::Result<i64, LaserError>,
) -> Result<Vec<u8>> {
    // K reports short scratch before committing any job transition. Grow by
    // actual demand, keeping even the last loan representable in the ABI.
    let limit = size
        .saturating_add(2)
        .saturating_mul(16)
        .min(u32::MAX as usize);
    let mut events = vec![0; limit.min(4096)];
    let mut text = vec![0; size];
    bytes(|dst| loop {
        let n = f(&mut events, &mut text, dst)?;
        if n != -4294967296 || events.len() == limit {
            return Ok(n);
        }
        events = vec![0; events.len().saturating_mul(2).min(limit)];
    })
}
pub fn display(p: &Path) -> Vec<u8> {
    p.display().to_string().into_bytes()
}

// The two cells belong to K. Preserve the complete backing on a growth
// request and retry only the copy, never the file or process operation.
#[derive(Default)]
pub struct Storage {
    cells: [u32; 2],
    backing: Vec<u8>,
}
impl Storage {
    pub fn pair_count(&self) -> u32 {
        self.cells[1] / 2
    }
    pub fn source(&self, verified: &[u8]) -> Result<Vec<u8>> {
        let pairs = self.lend();
        let mut scratch = vec![0; pairs.len() + 64 * verified.len()];
        bytes(|d| at_world_assembled(pairs, verified, &mut scratch, d))
    }
    pub fn lend(&self) -> &[u8] {
        &self.backing[..self.cells[0] as usize]
    }
    pub fn read(&self, index: u32) -> Result<Vec<u8>> {
        bytes(|dst| at_world_borrow(&self.cells, &self.backing, index, dst))
    }
    pub fn capture(&mut self, value: &[u8]) -> Result<()> {
        loop {
            let n = at_world_capture(&mut self.cells, value, &mut self.backing)
                .map_err(|e| format!("world capture trapped {e:?}"))?;
            if n >= 0 {
                return Ok(());
            }
            if n == -4294967296 {
                return Err("invalid world capture storage".into());
            }
            self.backing.resize((-n) as usize, 0);
        }
    }
}
