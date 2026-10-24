mod btree;

use btree::Tree;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::process;

/// Records are stored as their canonical printed tail, "NAME QTY TAGS".
fn main() {
    let path = match std::env::args_os().nth(1).or_else(|| std::env::var_os("KV_INPUT")) {
        Some(p) => p,
        None => {
            eprintln!("usage: kvstore SCRIPT (or set KV_INPUT)");
            process::exit(2);
        }
    };
    let file = match File::open(&path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("kvstore: {}: {}", path.to_string_lossy(), e);
            process::exit(2);
        }
    };
    let stdout = io::stdout();
    let mut out = Out { buf: Vec::with_capacity(1 << 17), sink: stdout.lock() };
    let mut store = Store::new();
    let mut reader = BufReader::with_capacity(1 << 16, file);
    let mut line = Vec::with_capacity(256);
    let mut lineno = 0u64;
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                eprintln!("kvstore: read error: {}", e);
                process::exit(2);
            }
        }
        lineno += 1;
        if line.last() == Some(&b'\n') {
            line.pop();
        }
        if line.is_empty() || line[0] == b'#' {
            continue;
        }
        if !store.exec(&line, &mut out.buf) {
            out.buf.extend_from_slice(b"error line ");
            push_u64(&mut out.buf, lineno);
            out.buf.push(b'\n');
        }
        out.maybe_flush();
    }
    out.flush();
}

struct Out<W: Write> {
    buf: Vec<u8>,
    sink: W,
}

impl<W: Write> Out<W> {
    #[inline]
    fn maybe_flush(&mut self) {
        if self.buf.len() >= 1 << 16 {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if self.sink.write_all(&self.buf).and_then(|_| self.sink.flush()).is_err() {
            process::exit(1);
        }
        self.buf.clear();
    }
}

enum Pos {
    /// Before the first key >= this.
    From(u64),
    /// Just after this key.
    After(u64),
    End,
}

struct Cursor {
    name: Vec<u8>,
    epoch: u64,
    pos: Pos,
}

struct Store {
    tree: Tree,
    /// Bumped by every mutation; a cursor opened at an older epoch is invalid.
    epoch: u64,
    cursors: Vec<Cursor>,
}

impl Store {
    fn new() -> Store {
        Store { tree: Tree::new(), epoch: 0, cursors: Vec::new() }
    }

    /// Runs one non-blank, non-comment line; false means it was malformed.
    fn exec(&mut self, line: &[u8], out: &mut Vec<u8>) -> bool {
        let mut f: [&[u8]; 5] = [&[]; 5];
        let mut nf = 0;
        for field in line.split(|&b| b == b' ') {
            if field.is_empty() || nf == f.len() {
                return false;
            }
            f[nf] = field;
            nf += 1;
        }
        match (f[0], nf) {
            (b"put", 5) => {
                let Some(k) = parse_key(f[1]) else { return false };
                if !valid_name(f[2]) || parse_qty(f[3]).is_none() || !valid_tags(f[4]) {
                    return false;
                }
                let value = &line[line.len() - (f[2].len() + f[3].len() + f[4].len() + 2)..];
                self.epoch += 1;
                out.extend_from_slice(if self.tree.put(k, value) { b"inserted\n" } else { b"updated\n" });
            }
            (b"get", 2) => {
                let Some(k) = parse_key(f[1]) else { return false };
                match self.tree.get(k) {
                    Some(v) => push_record(out, k, v),
                    None => out.extend_from_slice(b"missing\n"),
                }
            }
            (b"del", 2) => {
                let Some(k) = parse_key(f[1]) else { return false };
                if self.tree.remove(k) {
                    self.epoch += 1;
                    out.extend_from_slice(b"deleted\n");
                } else {
                    out.extend_from_slice(b"missing\n");
                }
            }
            (b"scan", 3) => {
                let (Some(lo), Some(hi)) = (parse_key(f[1]), parse_key(f[2])) else { return false };
                let mut n = 0u64;
                self.tree.range(lo, hi, &mut |k, v| {
                    push_record(out, k, v);
                    n += 1;
                });
                out.extend_from_slice(b"scan ");
                push_u64(out, n);
                out.push(b'\n');
            }
            (b"count", 1) => {
                out.extend_from_slice(b"count ");
                push_u64(out, self.tree.len() as u64);
                out.push(b'\n');
            }
            (b"stats", 1) => {
                out.extend_from_slice(b"stats height ");
                push_u64(out, self.tree.height() as u64);
                out.extend_from_slice(b" nodes ");
                push_u64(out, self.tree.node_count() as u64);
                out.extend_from_slice(b" keys ");
                push_u64(out, self.tree.len() as u64);
                out.push(b'\n');
            }
            (b"check", 1) => {
                out.extend_from_slice(if self.tree.check() { b"check ok\n" } else { b"check failed\n" });
            }
            (b"open", 3) => {
                let Some(lo) = parse_key(f[2]) else { return false };
                if !valid_cursor(f[1]) {
                    return false;
                }
                let cursor = Cursor { name: f[1].to_vec(), epoch: self.epoch, pos: Pos::From(lo) };
                match self.cursors.iter_mut().find(|c| c.name == f[1]) {
                    Some(c) => *c = cursor,
                    None => self.cursors.push(cursor),
                }
                push_named(out, b"opened ", f[1]);
            }
            (b"next", 2) => {
                if !valid_cursor(f[1]) {
                    return false;
                }
                let Some(c) = self.cursors.iter_mut().find(|c| c.name == f[1]) else {
                    push_named(out, b"no cursor ", f[1]);
                    return true;
                };
                if c.epoch != self.epoch {
                    out.extend_from_slice(b"invalidated\n");
                    return true;
                }
                let from = match c.pos {
                    Pos::From(k) => Some(k),
                    Pos::After(k) => k.checked_add(1),
                    Pos::End => None,
                };
                match from.and_then(|k| self.tree.seek(k)) {
                    Some((k, v)) => {
                        c.pos = Pos::After(k);
                        push_record(out, k, v);
                    }
                    None => {
                        c.pos = Pos::End;
                        out.extend_from_slice(b"end\n");
                    }
                }
            }
            (b"close", 2) => {
                if !valid_cursor(f[1]) {
                    return false;
                }
                match self.cursors.iter().position(|c| c.name == f[1]) {
                    Some(i) => {
                        self.cursors.swap_remove(i);
                        push_named(out, b"closed ", f[1]);
                    }
                    None => push_named(out, b"no cursor ", f[1]),
                }
            }
            (b"save", 1) => {
                out.extend_from_slice(b"image ");
                self.save_hex(out);
                out.push(b'\n');
            }
            (b"load", 2) => match decode_image(f[1]) {
                Some(records) => {
                    let mut tree = Tree::new();
                    let n = records.len();
                    for (k, v) in records {
                        tree.insert_new(k, v);
                    }
                    self.tree = tree;
                    self.epoch += 1;
                    out.extend_from_slice(b"loaded ");
                    push_u64(out, n as u64);
                    out.push(b'\n');
                }
                None => out.extend_from_slice(b"bad image\n"),
            },
            _ => return false,
        }
        true
    }

    fn save_hex(&self, out: &mut Vec<u8>) {
        let mut img = Vec::with_capacity(9 + self.tree.len() * 32);
        img.extend_from_slice(b"LKV1\x01");
        img.extend_from_slice(&(self.tree.len() as u32).to_le_bytes());
        self.tree.for_each(&mut |k, v| {
            img.extend_from_slice(&k.to_le_bytes());
            let mut parts = v.splitn(3, |&b| b == b' ');
            let (name, qty, tags) = (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap());
            push_str16(&mut img, name);
            img.extend_from_slice(&parse_qty(qty).unwrap().to_le_bytes());
            if tags == b"-" {
                img.extend_from_slice(&0u16.to_le_bytes());
            } else {
                let count = tags.iter().filter(|&&b| b == b',').count() + 1;
                img.extend_from_slice(&(count as u16).to_le_bytes());
                for tag in tags.split(|&b| b == b',') {
                    push_str16(&mut img, tag);
                }
            }
        });
        const HEX: &[u8; 16] = b"0123456789abcdef";
        out.reserve(img.len() * 2);
        for b in img {
            out.push(HEX[(b >> 4) as usize]);
            out.push(HEX[(b & 15) as usize]);
        }
    }
}

fn push_str16(img: &mut Vec<u8>, s: &[u8]) {
    img.extend_from_slice(&(s.len() as u16).to_le_bytes());
    img.extend_from_slice(s);
}

/// Decodes and validates a hex image into its records, in image order.
fn decode_image(hex: &[u8]) -> Option<Vec<(u64, Box<[u8]>)>> {
    fn nibble(c: u8) -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            _ => None,
        }
    }
    if hex.len() % 2 != 0 {
        return None;
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.chunks_exact(2) {
        bytes.push(nibble(pair[0])? << 4 | nibble(pair[1])?);
    }
    let mut r = Reader { b: &bytes, pos: 0 };
    if r.take(4)? != b"LKV1" || r.take(1)? != [1] {
        return None;
    }
    let count = r.u32()? as usize;
    // Each record needs at least 21 bytes; don't trust count for allocation.
    let mut records = Vec::with_capacity(count.min(bytes.len() / 21));
    let mut prev: Option<u64> = None;
    for _ in 0..count {
        let key = r.u64()?;
        if prev.is_some_and(|p| key <= p) {
            return None;
        }
        prev = Some(key);
        let mut value = Vec::with_capacity(32);
        let name = r.str16()?;
        value.extend_from_slice(name);
        value.push(b' ');
        let qty = r.u64()? as i64;
        push_i64(&mut value, qty);
        value.push(b' ');
        let ntags = r.u16()? as usize;
        if ntags > 16 {
            return None;
        }
        if ntags == 0 {
            value.push(b'-');
        }
        for j in 0..ntags {
            if j > 0 {
                value.push(b',');
            }
            value.extend_from_slice(r.str16()?);
        }
        records.push((key, value.into_boxed_slice()));
    }
    if r.pos != bytes.len() {
        return None;
    }
    Some(records)
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.pos..self.pos.checked_add(n)?)?;
        self.pos += n;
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
    /// A length-prefixed string obeying the name rules.
    fn str16(&mut self) -> Option<&'a [u8]> {
        let n = self.u16()? as usize;
        let s = self.take(n)?;
        valid_name(s).then_some(s)
    }
}

fn parse_key(s: &[u8]) -> Option<u64> {
    if s.is_empty() || s.len() > 20 || (s[0] == b'0' && s.len() > 1) {
        return None;
    }
    let mut v: u64 = 0;
    for &c in s {
        let d = c.wrapping_sub(b'0');
        if d > 9 {
            return None;
        }
        v = v.checked_mul(10)?.checked_add(d as u64)?;
    }
    Some(v)
}

fn parse_qty(s: &[u8]) -> Option<i64> {
    match s.strip_prefix(b"-") {
        Some(mag) => {
            let m = parse_key(mag)?;
            if m == 0 || m > 1 << 63 {
                return None;
            }
            Some((m as i64).wrapping_neg())
        }
        None => {
            let m = parse_key(s)?;
            i64::try_from(m).ok()
        }
    }
}

fn valid_name(s: &[u8]) -> bool {
    !s.is_empty() && s.len() <= 64 && s.iter().all(|&c| c.is_ascii_alphanumeric() || c == b'_')
}

fn valid_tags(s: &[u8]) -> bool {
    if s == b"-" {
        return true;
    }
    let mut n = 0;
    for tag in s.split(|&b| b == b',') {
        n += 1;
        if n > 16 || !valid_name(tag) {
            return false;
        }
    }
    true
}

fn valid_cursor(s: &[u8]) -> bool {
    !s.is_empty()
        && s.len() <= 8
        && s[0].is_ascii_lowercase()
        && s[1..].iter().all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

fn push_record(out: &mut Vec<u8>, k: u64, v: &[u8]) {
    push_u64(out, k);
    out.push(b' ');
    out.extend_from_slice(v);
    out.push(b'\n');
}

fn push_named(out: &mut Vec<u8>, prefix: &[u8], name: &[u8]) {
    out.extend_from_slice(prefix);
    out.extend_from_slice(name);
    out.push(b'\n');
}

#[inline]
fn push_u64(out: &mut Vec<u8>, mut v: u64) {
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

fn push_i64(out: &mut Vec<u8>, v: i64) {
    if v < 0 {
        out.push(b'-');
    }
    push_u64(out, v.unsigned_abs());
}
