mod btree;

use btree::{Tree, Val};
use std::collections::HashMap;
use std::io::Write;

const MAX_TAGS: usize = 16;
const MAX_NAME: usize = 64;

fn valid_name(s: &[u8]) -> bool {
    !s.is_empty() && s.len() <= MAX_NAME && s.iter().all(|&c| c.is_ascii_alphanumeric() || c == b'_')
}

fn valid_cursor(s: &[u8]) -> bool {
    !s.is_empty()
        && s.len() <= 8
        && s[0].is_ascii_lowercase()
        && s[1..].iter().all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// `0` or a nonzero digit followed by digits, at most u64::MAX.
fn parse_u64(s: &[u8]) -> Option<u64> {
    if s.is_empty() || (s[0] == b'0' && s.len() > 1) {
        return None;
    }
    let mut v: u64 = 0;
    for &c in s {
        if !c.is_ascii_digit() {
            return None;
        }
        v = v.checked_mul(10)?.checked_add((c - b'0') as u64)?;
    }
    Some(v)
}

fn parse_i64(s: &[u8]) -> Option<i64> {
    if let Some(rest) = s.strip_prefix(b"-") {
        let m = parse_u64(rest)?;
        if m == 0 || m > 1u64 << 63 {
            return None;
        }
        Some((m as i64).wrapping_neg())
    } else {
        let m = parse_u64(s)?;
        i64::try_from(m).ok()
    }
}

/// Parse the TAGS field: `-` or 1..=16 valid tags joined by `,`.
fn parse_tags(s: &[u8]) -> Option<&[u8]> {
    if s == b"-" {
        return Some(b"");
    }
    let mut count = 0;
    for t in s.split(|&c| c == b',') {
        count += 1;
        if count > MAX_TAGS || !valid_name(t) {
            return None;
        }
    }
    Some(s)
}

fn to_box_str(s: &[u8]) -> Box<str> {
    // Callers only pass validated ASCII.
    std::str::from_utf8(s).unwrap().into()
}

struct Cursor {
    next_lo: u64,
    done: bool,
    version: u64,
}

struct Store {
    tree: Tree,
    version: u64,
    cursors: HashMap<Vec<u8>, Cursor>,
    out: Vec<u8>,
}

fn write_u64(out: &mut Vec<u8>, mut v: u64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    out.extend_from_slice(&buf[i..]);
}

fn write_i64(out: &mut Vec<u8>, v: i64) {
    if v < 0 {
        out.push(b'-');
    }
    write_u64(out, v.unsigned_abs());
}

fn write_record(out: &mut Vec<u8>, k: u64, v: &Val) {
    write_u64(out, k);
    out.push(b' ');
    out.extend_from_slice(v.name.as_bytes());
    out.push(b' ');
    write_i64(out, v.qty);
    out.push(b' ');
    if v.tags.is_empty() {
        out.push(b'-');
    } else {
        out.extend_from_slice(v.tags.as_bytes());
    }
    out.push(b'\n');
}

const HEX: &[u8; 16] = b"0123456789abcdef";

fn hex_val(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

fn decode_hex(s: &[u8]) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    s.chunks_exact(2).map(|p| Some(hex_val(p[0])? << 4 | hex_val(p[1])?)).collect()
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let s = self.b.get(self.pos..end)?;
        self.pos = end;
        Some(s)
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
}

/// Decode and validate a whole image into its records.
fn parse_image(bytes: &[u8]) -> Option<Vec<(u64, Val)>> {
    let mut r = Reader { b: bytes, pos: 0 };
    if r.take(4)? != b"LKV1" || r.take(1)? != [1] {
        return None;
    }
    let count = r.u32()?;
    let mut recs: Vec<(u64, Val)> = Vec::new();
    let mut prev: Option<u64> = None;
    for _ in 0..count {
        let k = r.u64()?;
        if prev.is_some_and(|p| k <= p) {
            return None;
        }
        prev = Some(k);
        let nl = r.u16()? as usize;
        let name = r.take(nl)?;
        if !valid_name(name) {
            return None;
        }
        let qty = r.u64()? as i64;
        let tc = r.u16()? as usize;
        if tc > MAX_TAGS {
            return None;
        }
        let mut tags = Vec::new();
        for j in 0..tc {
            let tl = r.u16()? as usize;
            let t = r.take(tl)?;
            if !valid_name(t) {
                return None;
            }
            if j > 0 {
                tags.push(b',');
            }
            tags.extend_from_slice(t);
        }
        recs.push((k, Val { name: to_box_str(name), qty, tags: to_box_str(&tags) }));
    }
    if r.pos != bytes.len() {
        return None;
    }
    Some(recs)
}

impl Store {
    fn new() -> Store {
        Store { tree: Tree::new(), version: 0, cursors: HashMap::new(), out: Vec::with_capacity(1 << 20) }
    }

    fn line(&mut self, lineno: usize, line: &[u8]) {
        if line.is_empty() || line[0] == b'#' {
            return;
        }
        if !self.exec(line) {
            self.out.extend_from_slice(b"error line ");
            write_u64(&mut self.out, lineno as u64);
            self.out.push(b'\n');
        }
    }

    /// Run one line; false if it is malformed.
    fn exec(&mut self, line: &[u8]) -> bool {
        let mut f: [&[u8]; 6] = [b""; 6];
        let mut nf = 0;
        for part in line.split(|&c| c == b' ') {
            if part.is_empty() || nf == f.len() {
                return false;
            }
            f[nf] = part;
            nf += 1;
        }
        let out = &mut self.out;
        match (f[0], nf) {
            (b"put", 5) => {
                let (Some(k), true, Some(qty), Some(tags)) =
                    (parse_u64(f[1]), valid_name(f[2]), parse_i64(f[3]), parse_tags(f[4]))
                else {
                    return false;
                };
                let v = Val { name: to_box_str(f[2]), qty, tags: to_box_str(tags) };
                let inserted = self.tree.put(k, v);
                self.version += 1;
                out.extend_from_slice(if inserted { b"inserted\n" } else { b"updated\n" });
            }
            (b"get", 2) => {
                let Some(k) = parse_u64(f[1]) else { return false };
                match self.tree.get(k) {
                    Some(v) => write_record(out, k, v),
                    None => out.extend_from_slice(b"missing\n"),
                }
            }
            (b"del", 2) => {
                let Some(k) = parse_u64(f[1]) else { return false };
                if self.tree.del(k) {
                    self.version += 1;
                    out.extend_from_slice(b"deleted\n");
                } else {
                    out.extend_from_slice(b"missing\n");
                }
            }
            (b"scan", 3) => {
                let (Some(lo), Some(hi)) = (parse_u64(f[1]), parse_u64(f[2])) else {
                    return false;
                };
                let mut n = 0u64;
                self.tree.range(lo, hi, &mut |k, v| {
                    write_record(out, k, v);
                    n += 1;
                });
                out.extend_from_slice(b"scan ");
                write_u64(out, n);
                out.push(b'\n');
            }
            (b"count", 1) => {
                out.extend_from_slice(b"count ");
                write_u64(out, self.tree.len() as u64);
                out.push(b'\n');
            }
            (b"stats", 1) => {
                out.extend_from_slice(b"stats height ");
                write_u64(out, self.tree.height() as u64);
                out.extend_from_slice(b" nodes ");
                write_u64(out, self.tree.node_count() as u64);
                out.extend_from_slice(b" keys ");
                write_u64(out, self.tree.len() as u64);
                out.push(b'\n');
            }
            (b"check", 1) => {
                out.extend_from_slice(if self.tree.check() { b"check ok\n" } else { b"check failed\n" });
            }
            (b"open", 3) => {
                let (true, Some(lo)) = (valid_cursor(f[1]), parse_u64(f[2])) else {
                    return false;
                };
                self.cursors.insert(f[1].to_vec(), Cursor { next_lo: lo, done: false, version: self.version });
                out.extend_from_slice(b"opened ");
                out.extend_from_slice(f[1]);
                out.push(b'\n');
            }
            (b"next", 2) => {
                if !valid_cursor(f[1]) {
                    return false;
                }
                let Some(c) = self.cursors.get_mut(f[1]) else {
                    out.extend_from_slice(b"no cursor ");
                    out.extend_from_slice(f[1]);
                    out.push(b'\n');
                    return true;
                };
                if c.version != self.version {
                    out.extend_from_slice(b"invalidated\n");
                } else if c.done {
                    out.extend_from_slice(b"end\n");
                } else {
                    match self.tree.lower_bound(c.next_lo) {
                        Some((k, v)) => {
                            write_record(out, k, v);
                            match k.checked_add(1) {
                                Some(n) => c.next_lo = n,
                                None => c.done = true,
                            }
                        }
                        None => {
                            c.done = true;
                            out.extend_from_slice(b"end\n");
                        }
                    }
                }
            }
            (b"close", 2) => {
                if !valid_cursor(f[1]) {
                    return false;
                }
                if self.cursors.remove(f[1]).is_some() {
                    out.extend_from_slice(b"closed ");
                } else {
                    out.extend_from_slice(b"no cursor ");
                }
                out.extend_from_slice(f[1]);
                out.push(b'\n');
            }
            (b"save", 1) => self.save(),
            (b"load", 2) => {
                match decode_hex(f[1]).as_deref().and_then(parse_image) {
                    Some(recs) => {
                        let n = recs.len();
                        let mut t = Tree::new();
                        for (k, v) in recs {
                            t.put(k, v);
                        }
                        self.tree = t;
                        self.version += 1;
                        out.extend_from_slice(b"loaded ");
                        write_u64(out, n as u64);
                        out.push(b'\n');
                    }
                    None => out.extend_from_slice(b"bad image\n"),
                }
            }
            _ => return false,
        }
        true
    }

    fn save(&mut self) {
        let mut img: Vec<u8> = Vec::new();
        img.extend_from_slice(b"LKV1\x01");
        img.extend_from_slice(&(self.tree.len() as u32).to_le_bytes());
        self.tree.for_each(&mut |k, v| {
            img.extend_from_slice(&k.to_le_bytes());
            img.extend_from_slice(&(v.name.len() as u16).to_le_bytes());
            img.extend_from_slice(v.name.as_bytes());
            img.extend_from_slice(&v.qty.to_le_bytes());
            let tags: &[u8] = v.tags.as_bytes();
            let tc = if tags.is_empty() { 0 } else { tags.split(|&c| c == b',').count() };
            img.extend_from_slice(&(tc as u16).to_le_bytes());
            if tc > 0 {
                for t in tags.split(|&c| c == b',') {
                    img.extend_from_slice(&(t.len() as u16).to_le_bytes());
                    img.extend_from_slice(t);
                }
            }
        });
        let out = &mut self.out;
        out.reserve(6 + img.len() * 2 + 1);
        out.extend_from_slice(b"image ");
        for b in img {
            out.push(HEX[(b >> 4) as usize]);
            out.push(HEX[(b & 15) as usize]);
        }
        out.push(b'\n');
    }
}

fn main() {
    let path = std::env::args_os().nth(1).or_else(|| std::env::var_os("KV_INPUT"));
    let Some(path) = path else {
        eprintln!("usage: kvstore SCRIPT (or set KV_INPUT)");
        std::process::exit(2);
    };
    let input = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("kvstore: {}: {}", path.to_string_lossy(), e);
            std::process::exit(2);
        }
    };
    let mut store = Store::new();
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    for (i, line) in input.split(|&c| c == b'\n').enumerate() {
        store.line(i + 1, line);
        if store.out.len() >= 1 << 20 {
            lock.write_all(&store.out).unwrap();
            store.out.clear();
        }
    }
    lock.write_all(&store.out).unwrap();
    lock.flush().unwrap();
}
