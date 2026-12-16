//! Compare K with Rust on generated inputs.
//!
//! usage: fuzz ENVELOPE_BIN N SEED
//!
//! Takes the account fixture frame and the items paged frame from
//! envelope.rs's output, then for N iterations each:
//! - edits a frame (truncation, byte changes, appended bytes, a new
//!   digest, settings block or length) and records Rust's
//!   decode_account and decode_with_account, or decode_paged and
//!   decode_with_paging, with a random reader and admission;
//! - draws a random paging (kind, pointer, query, cap) for the items
//!   plan and records Rust's from_plan_paged and decode_paged;
//! - draws a query name and compares paging_query_param_ok;
//! - draws a URL and a name and compares paging_query_collision.
//! Every scalar value is compared for the refused-character rule. Each
//! record goes through the K probe, as in drive.rs. Prints counts and
//! the first differing inputs as JSON.
#![allow(dead_code)]
include!(env!("FUZZ_BINDINGS"));
use exact_plan::bytes::Writer;
use exact_plan::collection::{
    paging_query_collision, paging_query_param_ok, AccountPartition, Admission, CollectionPlan,
    Error, Paging, Refusal, ACCOUNT_ORIGIN_DIGEST, DIGEST, SERVED_PAGED_DIGEST,
};
use exact_plan::{PlanError, Units};

include!("record.rs");

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }
}

fn take<'a>(data: &'a [u8], i: &mut usize) -> &'a [u8] {
    let n = u32::from_le_bytes(data[*i..*i + 4].try_into().unwrap()) as usize;
    *i += 4 + n;
    &data[*i - n..*i]
}

/// The end of the record at i (layout in envelopes.py).
fn end(data: &[u8], mut i: usize) -> usize {
    take(data, &mut i);
    let op = data[i];
    i += 3;
    take(data, &mut i);
    take(data, &mut i);
    let status = data[i];
    i += 1;
    match status {
        0 if op == 3 || op == 6 => {
            take(data, &mut i);
        }
        0 => {
            take(data, &mut i);
            take(data, &mut i);
            i += 1;
            take(data, &mut i);
            let n = u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize;
            i += 4 + 8 * n + 1;
        }
        1 => i += 20,
        2 => {
            take(data, &mut i);
            i += 4;
            take(data, &mut i);
            i += 20;
        }
        3 => {
            take(data, &mut i);
        }
        s => panic!("status {s}"),
    }
    i
}

/// The input of the first record with this name, op, reader and admission.
fn input(data: &[u8], name: &str, op: u8, reader: u8, admission: u8) -> Vec<u8> {
    let mut i = 0;
    while i < data.len() {
        let next = end(data, i);
        let mut at = i;
        let n = take(data, &mut at);
        let (o, r, a) = (data[at], data[at + 1], data[at + 2]);
        at += 3;
        let bytes = take(data, &mut at);
        if n == name.as_bytes() && o == op && (op == 4 || r == reader) && a == admission {
            return bytes.to_vec();
        }
        i = next;
    }
    panic!("no record {name}")
}

struct Probe {
    normalized: Vec<u8>,
    body: Vec<u8>,
    scratch: Vec<u32>,
    map: Vec<u64>,
    records: usize,
    outcomes: [usize; 4],
    failed: Vec<String>,
}

impl Probe {
    /// Replay every record in bytes; keep the first differences.
    fn replay(&mut self, bytes: &[u8]) {
        let mut i = 0;
        while i < bytes.len() {
            let next = end(bytes, i);
            let record = &bytes[i..next];
            let mut at = 0;
            take(record, &mut at);
            at += 3;
            take(record, &mut at);
            take(record, &mut at);
            self.outcomes[record[at] as usize] += 1;
            loop {
                let code = match ffi::plan_fuzz_envelope(record, &mut self.normalized, &mut self.body, &mut self.scratch, &mut self.map) {
                    Ok(code) => code,
                    Err(e) => {
                        if self.failed.is_empty() {
                            std::fs::write("trap.bin", record).unwrap();
                        }
                        eprintln!("trap {e:?}");
                        1_000_000
                    }
                };
                match code {
                    100 => {
                        let n = self.normalized.len() * 2;
                        self.normalized.resize(n, 0);
                        self.body.resize(n, 0);
                    }
                    101 => self.scratch.resize(self.scratch.len() * 2, 0),
                    102 => self.map.resize(self.map.len() * 2, 0),
                    0 => break,
                    code => {
                        if self.failed.len() < 5 {
                            let hex: String = record.iter().take(400).map(|b| format!("{b:02x}")).collect();
                            self.failed.push(format!("code {code} record {hex}"));
                        } else {
                            self.failed.push(String::new());
                        }
                        break;
                    }
                }
                assert!(self.normalized.len() < 1 << 24 && self.scratch.len() < 1 << 24 && self.map.len() < 1 << 24);
            }
            self.records += 1;
            i = next;
        }
    }
}

fn blocks(frame: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let a = u32::from_le_bytes(frame[12..16].try_into().unwrap()) as usize;
    let settings = frame[16..16 + a].to_vec();
    let b = 16 + a;
    let n = u32::from_le_bytes(frame[b..b + 4].try_into().unwrap()) as usize;
    (settings, frame[b + 4..b + 4 + n].to_vec())
}

const POINTERS: &[&str] = &["/next", "/items", "/items/next", "", "/", "next", "/a~1b", "/a~0", "/a~2", "/meta/next", "/next/", "//", "/~", "/\u{e9}"];

fn scalar(r: &mut Rng) -> char {
    const SPECIAL: &[char] = &[
        '?', '&', '=', '#', '%', '+', ' ', '~', '/', '\t', '\n', '\r', '\u{b}', '\u{c}', '\u{0}', '\u{1f}',
        '\u{7f}', '\u{80}', '\u{85}', '\u{9f}', '\u{a0}', '\u{a1}', '\u{1680}', '\u{2000}', '\u{200a}',
        '\u{200b}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}', '\u{e9}',
        '\u{fffd}', '\u{1f600}', '\u{10ffff}',
    ];
    match r.below(4) {
        0 | 1 => (b'a' + r.below(26) as u8) as char,
        2 => *r.pick(SPECIAL),
        _ => loop {
            if let Some(c) = char::from_u32(r.below(0x110000) as u32) {
                break c;
            }
        },
    }
}

fn name(r: &mut Rng) -> String {
    match r.below(10) {
        0 => "x".repeat(250 + r.below(12)),
        1 => "\u{e9}".repeat(126 + r.below(4)),
        _ => (0..r.below(8)).map(|_| scalar(r)).collect(),
    }
}

/// One form-urlencoded key or value piece: raw text or a %XX escape.
fn piece(r: &mut Rng) -> String {
    const ESCAPES: &[&str] = &["%73", "%2B", "%2b", "%20", "%25", "%3D", "%26", "%C3%A9", "%c3%a9", "%FF", "%FE", "%E2%80", "%EF%BF%BD", "%F0%9F%98", "%C0%80", "%ZZ", "%", "%4", "%e"];
    match r.below(3) {
        0 => r.pick(ESCAPES).to_string(),
        _ => {
            let c = scalar(r);
            if c == '&' || c == '#' { 'a'.to_string() } else { c.to_string() }
        }
    }
}

fn url(r: &mut Rng) -> (String, Vec<String>) {
    let mut keys = vec![];
    let mut u = String::from("https://products.example/items");
    if r.below(5) > 0 {
        u.push('?');
        for i in 0..r.below(5) {
            if i > 0 {
                u.push('&');
            }
            let key: String = (0..r.below(4)).map(|_| piece(r)).collect();
            u.push_str(&key);
            keys.push(key);
            if r.below(2) == 0 {
                u.push('=');
                let value: String = (0..r.below(3)).map(|_| piece(r)).collect();
                u.push_str(&value);
            }
        }
    }
    if r.below(6) == 0 {
        u.push('#');
        u.push_str(&(0..r.below(4)).map(|_| piece(r)).collect::<String>());
        u.push_str(if r.below(2) == 0 { "&cursor=1" } else { "?a" });
    }
    (u, keys)
}

/// A key as form decoding reads it, to make collisions common.
fn decoded(key: &str) -> String {
    let b = key.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if b[i] == b'%' && i + 2 < b.len() && hex(b[i + 1]).is_some() && hex(b[i + 2]).is_some() {
            out.push((hex(b[i + 1]).unwrap() * 16 + hex(b[i + 2]).unwrap()) as u8);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let n: usize = args[2].parse().unwrap();
    let mut r = Rng(args[3].parse::<u64>().unwrap() | 1);
    let account = input(&data, "account", 1, 1, 0);
    let auth = input(&data, "notebook-auth", 1, 1, 0);
    let paged_frame = input(&data, "items#frame", 4, 0, 0);
    let (_, origin) = blocks(&account);
    let (_, served) = blocks(&paged_frame);
    let items = CollectionPlan::decode_served_extended(&served, Admission::Open).unwrap();
    let mut probe = Probe { normalized: vec![0; 1 << 14], body: vec![0; 1 << 14], scratch: vec![0; 1 << 12], map: vec![0; 1 << 11], records: 0, outcomes: [0; 4], failed: vec![] };
    let mut frames = 0;
    let mut pagings = 0;
    for _ in 0..n {
        // An edited frame.
        let bases = [&account, &auth, &paged_frame];
        let mut f = (*r.pick(&bases)).clone();
        for _ in 0..1 + r.below(3) {
            match r.below(7) {
                0 => f.truncate(r.below(f.len() + 1)),
                1 if !f.is_empty() => {
                    let at = r.below(f.len().min(40));
                    f[at] = r.next() as u8;
                }
                2 if !f.is_empty() => {
                    let at = r.below(f.len());
                    f[at] = r.next() as u8;
                }
                3 => f.extend((0..1 + r.below(4)).map(|_| r.next() as u8)),
                4 => {
                    let any = r.next();
                    let digest = *r.pick(&[ACCOUNT_ORIGIN_DIGEST, SERVED_PAGED_DIGEST, DIGEST, any]);
                    let settings: Vec<u8> = match r.below(3) {
                        0 => (0..r.below(4)).map(|_| if r.below(2) == 0 { 0 } else { r.next() as u8 }).collect(),
                        _ => {
                            let any = r.next() as u16;
                            let cap = *r.pick(&[0, 1, 50, 1000, 1001, any]);
                            let kind = r.below(4) as u8;
                            let pointer = *r.pick(POINTERS);
                            raw_settings(kind, pointer, &name(&mut r), cap)
                        }
                    };
                    let inner = if r.below(2) == 0 { &origin } else { &served };
                    f = frame(digest, [&settings, inner]);
                }
                5 if f.len() >= 16 => {
                    let v = r.below(24) as u32;
                    f[12..16].copy_from_slice(&v.to_le_bytes());
                }
                _ => {}
            }
        }
        let mut out = Out { bytes: vec![], count: 0 };
        let admission = if r.below(4) == 0 { r.below(3) as u8 } else { OPEN };
        let reader = r.below(4) as u8;
        if r.below(2) == 0 {
            out.decode_account("fuzz", &f, reader, admission);
        } else {
            out.decode_paged("fuzz", &f, reader, admission);
        }
        probe.replay(&out.bytes);
        frames += out.count;
        // A random paging of the items plan.
        let mut out = Out { bytes: vec![], count: 0 };
        let any = r.next() as u16;
        let cap = *r.pick(&[0u16, 1, 2, 50, 999, 1000, 1001, any]);
        if r.below(3) == 0 {
            let s = raw_settings(r.below(3) as u8, r.pick(POINTERS), &name(&mut r), cap);
            out.decode_paged("fuzz", &frame(SERVED_PAGED_DIGEST, [&s, &served]), 1, OPEN);
        } else {
            let cursor = (r.below(4) > 0).then(|| (r.pick(POINTERS).to_string(), name(&mut r)));
            paged(&mut out, "fuzz", &items, &served, &Paging::new(cap, cursor));
        }
        probe.replay(&out.bytes);
        pagings += out.count;
    }
    let mut query = (0usize, vec![]);
    let mut collision = (0usize, vec![]);
    let (mut accepted, mut collided) = (0usize, 0usize);
    for _ in 0..n {
        let s = name(&mut r);
        query.0 += 1;
        accepted += usize::from(paging_query_param_ok(&s));
        if ffi::plan_fuzz_query_ok(s.as_bytes()).unwrap() != paging_query_param_ok(&s) && query.1.len() < 5 {
            query.1.push(format!("{s:?}"));
        }
        let (u, keys) = url(&mut r);
        let q = match r.below(3) {
            0 if !keys.is_empty() => decoded(r.pick(&keys)),
            1 => "cursor".to_string(),
            _ => name(&mut r),
        };
        collision.0 += 1;
        collided += usize::from(paging_query_collision(&u, &q));
        if ffi::plan_fuzz_collision(u.as_bytes(), q.as_bytes()).unwrap() != paging_query_collision(&u, &q) && collision.1.len() < 5 {
            collision.1.push(format!("{u:?} {q:?}"));
        }
    }
    let mut chars = (0usize, vec![]);
    for c in (0..0x110000u32).filter_map(char::from_u32) {
        chars.0 += 1;
        let rust = c.is_whitespace() || c.is_control() || "?&=#".contains(c);
        if ffi::plan_fuzz_refused(c as u32).unwrap() != rust && chars.1.len() < 5 {
            chars.1.push(format!("U+{:04X}", c as u32));
        }
    }
    println!(
        "{{\"iterations\": {n}, \"frame_records\": {frames}, \"paging_records\": {pagings}, \"records\": {}, \"outcomes\": {:?}, \"record_failures\": {}, \"first\": {:?}, \"query\": [{}, {:?}], \"accepted\": {accepted}, \"collision\": [{}, {:?}], \"collided\": {collided}, \"chars\": [{}, {:?}]}}",
        probe.records, probe.outcomes, probe.failed.len(), probe.failed.iter().filter(|s| !s.is_empty()).collect::<Vec<_>>(), query.0, query.1, collision.0, collision.1, chars.0, chars.1
    );
}
