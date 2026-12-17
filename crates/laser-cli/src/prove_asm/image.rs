//! @ref LLP 0049.012.009#revision — look up an exact entry in a
//! finished Darwin image. Take its extent from the freshly checked
//! object. Mach-O symbols themselves do not carry a function size.
use super::{blake3_hex, fs, io, object_leaf};
use std::path::Path;

pub(super) struct Evidence {
    pub symbol: String,
    pub address: u64,
    pub digest: String,
    pub words: Vec<u32>,
    pub header: usize,
    pub packet: Vec<u32>,
    pub zero: bool,
}

struct Text {
    number: u32,
    address: u64,
    bytes: usize,
    offset: usize,
}

fn u32_at(s: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        s.get(i..i.checked_add(4)?)?.try_into().ok()?,
    ))
}
fn u64_at(s: &[u8], i: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        s.get(i..i.checked_add(8)?)?.try_into().ok()?,
    ))
}

fn field(s: &[u8], i: usize) -> Option<&[u8]> {
    Some(s.get(i..i + 16)?.split(|&c| c == 0).next()?)
}

fn entry(file: &[u8], name: &str, bytes: usize) -> Option<(u64, usize)> {
    if u32_at(file, 0)? != 0xfeedfacf || u32_at(file, 4)? != 0x0100000c || u32_at(file, 12)? != 2 {
        return None;
    }
    let mut commands = file.get(32..32 + u32_at(file, 20)? as usize)?;
    let mut n = 0u32;
    let mut table = None;
    let mut code = None;
    for _ in 0..u32_at(file, 16)? {
        let size = u32_at(commands, 4)? as usize;
        if size < 8 || size % 8 != 0 {
            return None;
        }
        let cmd = commands.get(..size)?;
        commands = commands.get(size..)?;
        match u32_at(cmd, 0)? {
            0x2 => {
                if table.replace(cmd).is_some() {
                    return None;
                }
            }
            0x19 => {
                let count = u32_at(cmd, 64)? as usize;
                if size != 72 + 80 * count {
                    return None;
                }
                for section in cmd[72..].chunks_exact(80) {
                    n = n.checked_add(1)?;
                    if field(section, 0)? != b"__text" || field(section, 16)? != b"__TEXT" {
                        continue;
                    }
                    let address = u64_at(section, 32)?;
                    let len = u64_at(section, 40)?;
                    let offset = u32_at(section, 48)? as u64;
                    let delta = address.checked_sub(u64_at(cmd, 24)?)?;
                    if code.is_some()
                        || field(cmd, 8)? != b"__TEXT"
                        || u32_at(cmd, 60)? & 4 == 0
                        || offset != u64_at(cmd, 40)?.checked_add(delta)?
                        || delta.checked_add(len)? > u64_at(cmd, 48)?.min(u64_at(cmd, 32)?)
                        || offset.checked_add(len)? > file.len() as u64
                        || address.checked_add(len).is_none()
                        || address % 4 != 0
                        || offset % 4 != 0
                    {
                        return None;
                    }
                    code = Some(Text {
                        number: n,
                        address,
                        bytes: len as usize,
                        offset: offset as usize,
                    });
                }
            }
            _ => {}
        }
    }
    if !commands.is_empty() {
        return None;
    }
    let text = code?;
    let tab = table?;
    let syms = u32_at(tab, 8)? as usize;
    let strings = u32_at(tab, 16)? as usize;
    let names = file.get(strings..strings + u32_at(tab, 20)? as usize)?;
    let records = file.get(syms..syms + 16 * u32_at(tab, 12)? as usize)?;
    let mut found = None;
    for sym in records.chunks_exact(16) {
        let key = names
            .get(u32_at(sym, 0)? as usize..)?
            .split(|&c| c == 0)
            .next()?;
        if key != name.as_bytes() {
            continue;
        }
        if sym[4] != 0x0f
            || u32::from(sym[5]) != text.number
            || sym[6] & 0x80 != 0
            || found.replace(u64_at(sym, 8)?).is_some()
        {
            return None;
        }
    }
    let address = found?;
    let start = address.checked_sub(text.address)? as usize;
    if start % 4 != 0 || start.checked_add(bytes)? > text.bytes {
        return None;
    }
    for sym in records.chunks_exact(16) {
        if u32::from(sym[5]) == text.number && sym[4] & 0xee == 0x0e {
            let pos = u64_at(sym, 8)?;
            if pos >= address && pos < address + bytes as u64 {
                let key = names
                    .get(u32_at(sym, 0)? as usize..)?
                    .split(|&c| c == 0)
                    .next()?;
                if key != name.as_bytes() {
                    return None;
                }
            }
        }
    }
    Some((address, text.offset + start))
}

pub(super) fn read(
    path: &Path,
    zero: bool,
    symbol: &str,
    report: &object_leaf::Report,
    packet: &[u32],
) -> Result<Evidence, String> {
    let file = fs::read(path).map_err(io)?;
    let bytes = report.words.len() * 4;
    let (address, offset) = entry(&file, symbol, bytes).ok_or_else(|| {
        format!("--require-linked-fold expected one Darwin Arm64 executable entry {symbol}")
    })?;
    let mut words = Vec::new();
    for (i, &expected) in report.words.iter().enumerate() {
        let word = u32_at(&file, offset + 4 * i).ok_or("short linked symbol")?;
        if word != expected {
            return Err(format!(
                "--require-linked-fold {symbol} differs from object at byte {}",
                4 * i
            ));
        }
        words.push(word);
    }
    Ok(Evidence {
        symbol: symbol.into(),
        address,
        digest: blake3_hex(&file),
        words,
        header: report.component.first().ok_or("missing loop header")? / 4,
        packet: packet.to_owned(),
        zero,
    })
}
