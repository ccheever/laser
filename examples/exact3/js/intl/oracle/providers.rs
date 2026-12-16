// Mutated real providers. Both consumers derive the same inputs from the
// same seed and the same three assets. The reference writes one answer per
// case; the K consumer reads it and compares before it advances.
//
// Each case starts from a real asset (minimal.bin, pruned.bin or
// calendars.bin), decodes its wire form with the small parser below, and
// applies one to three edits. Most edits land in the two payloads that
// `from_postcard` deserializes at open (IanaParser and CaseMapper); others
// change marker rows (drop, duplicate, reorder, retarget, checksum and
// singleton flags) or raw bytes of the encoded blob. Every case runs
// `from_bytes` and `from_postcard`. An opened catalogue then answers a
// fixed set of calls, so a damaged payload that Rust accepts must also
// serve the same answers. Panics are answers too.
use exact_js_intl_catalogue::{
    DateTimeOptions, IntlCatalogue, ListKind, ListWidth, NumberOptions, NumberStyle,
    CurrencyDisplay, PluralKind, PostcardBlobProvider, RelativeNumeric, RelativeUnit,
    RelativeWidth, StyleLength,
};
use std::fmt::Write as _;
use std::io::{self, BufRead, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

const IANA: [u8; 4] = [196, 146, 220, 221];
const CASEMAP: [u8; 4] = [241, 211, 211, 245];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn n(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
    }
    fn byte(&mut self) -> u8 {
        self.next().to_le_bytes()[3]
    }
}

#[derive(Clone)]
struct Marker {
    hash: [u8; 4],
    checksum: Option<u64>,
    singleton: bool,
    entries: Vec<(Vec<u8>, Vec<u8>, u64)>,
}

#[derive(Clone)]
struct Wire {
    payloads: Vec<Vec<u8>>,
    markers: Vec<Marker>,
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}
impl Reader<'_> {
    // Past the end reads zero, so the payload probes stop on damaged input.
    fn byte(&mut self) -> u8 {
        let v = self.b.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        v
    }
    fn var(&mut self) -> u64 {
        let mut v = 0u64;
        let mut shift = 0;
        loop {
            let b = self.byte();
            v |= u64::from(b & 127) << shift;
            if b < 128 {
                return v;
            }
            shift += 7;
            if shift > 63 {
                return v;
            }
        }
    }
    fn bytes(&mut self) -> Vec<u8> {
        let n = usize::try_from(self.var()).unwrap();
        let v = self.b[self.at..self.at + n].to_vec();
        self.at += n;
        v
    }
}

fn put(b: &mut Vec<u8>, mut n: u64) {
    while n >= 128 {
        b.push((n.to_le_bytes()[0] & 127) | 128);
        n >>= 7;
    }
    b.push(n.to_le_bytes()[0]);
}

fn put_bytes(b: &mut Vec<u8>, v: &[u8]) {
    put(b, u64::try_from(v.len()).unwrap());
    b.extend_from_slice(v);
}

impl Wire {
    fn parse(blob: &[u8]) -> Wire {
        assert_eq!(&blob[..8], b"EXICU02\0");
        let mut r = Reader { b: &blob[8..], at: 0 };
        let n = r.var();
        let payloads = (0..n).map(|_| r.bytes()).collect();
        let n = r.var();
        let markers = (0..n)
            .map(|_| {
                let hash = [r.byte(), r.byte(), r.byte(), r.byte()];
                let checksum = if r.byte() == 1 { Some(r.var()) } else { None };
                let singleton = r.byte() == 1;
                let k = r.var();
                let entries = (0..k).map(|_| (r.bytes(), r.bytes(), r.var())).collect();
                Marker {
                    hash,
                    checksum,
                    singleton,
                    entries,
                }
            })
            .collect();
        Wire { payloads, markers }
    }
    fn encode(&self) -> Vec<u8> {
        let mut b = b"EXICU02\0".to_vec();
        put(&mut b, u64::try_from(self.payloads.len()).unwrap());
        for p in &self.payloads {
            put_bytes(&mut b, p);
        }
        put(&mut b, u64::try_from(self.markers.len()).unwrap());
        for m in &self.markers {
            b.extend_from_slice(&m.hash);
            match m.checksum {
                Some(c) => {
                    b.push(1);
                    put(&mut b, c);
                }
                None => b.push(0),
            }
            b.push(u8::from(m.singleton));
            put(&mut b, u64::try_from(m.entries.len()).unwrap());
            for (l, a, i) in &m.entries {
                put_bytes(&mut b, l);
                put_bytes(&mut b, a);
                put(&mut b, *i);
            }
        }
        b
    }
    fn payload_of(&self, hash: [u8; 4]) -> Option<usize> {
        let m = self.markers.iter().find(|m| m.hash == hash)?;
        let (_, _, i) = m.entries.first()?;
        let i = usize::try_from(*i).ok()?;
        (i < self.payloads.len()).then_some(i)
    }
}

// Positions inside the CaseMap payload that the wire format makes
// interesting: the trie header varints, the trie type, the starts of the
// index, data and exception spans, and the exception table header.
fn casemap_points(p: &[u8]) -> Vec<usize> {
    let mut r = Reader { b: p, at: 0 };
    let mut points = vec![];
    for _ in 0..5 {
        points.push(r.at);
        if r.at >= p.len() {
            return points;
        }
        r.var();
    }
    points.push(r.at);
    r.at += 1;
    for _ in 0..3 {
        points.push(r.at);
        if r.at >= p.len() {
            return points;
        }
        let n = usize::try_from(r.var()).unwrap_or(usize::MAX);
        points.push(r.at);
        points.push(r.at + 1);
        if n > p.len() - r.at {
            return points;
        }
        r.at += n;
    }
    points.retain(|&x| x < p.len());
    points
}

// The IANA payload is a tag byte, the trie bytes and the 8-byte ids.
fn iana_ids(p: &[u8]) -> Option<(usize, usize)> {
    let mut r = Reader { b: p, at: 1 };
    if p.len() < 2 {
        return None;
    }
    let n = usize::try_from(r.var()).ok()?;
    r.at = r.at.checked_add(n)?;
    if r.at >= p.len() {
        return None;
    }
    let n = usize::try_from(r.var()).ok()?;
    (r.at + n <= p.len()).then_some((r.at, n))
}

fn edit_bytes(rng: &mut Rng, p: &mut Vec<u8>, at: usize) {
    if p.is_empty() {
        p.push(rng.byte());
        return;
    }
    let at = at.min(p.len() - 1);
    let count = 1 + rng.n(3);
    for k in 0..count {
        let i = (at + k).min(p.len() - 1);
        p[i] = match rng.n(12) {
            0 => p[i] ^ (1 << rng.n(8)),
            1 => 0,
            2 => 0x80,
            3 => 0xff,
            4 => b'A' + u8::try_from(rng.n(26)).unwrap(),
            5 => b'0' + u8::try_from(rng.n(10)).unwrap(),
            6 => *[b'-', b'_', b'/', b' ', b'.', 0x7f, 0x01].get(rng.n(7)).unwrap(),
            7 => p[i].wrapping_add(1),
            8 => p[i].wrapping_sub(1),
            9 => 0x80 | rng.byte(),
            10 => rng.byte() & 0x7f,
            _ => rng.byte(),
        };
    }
}

fn edit_payload(rng: &mut Rng, p: &mut Vec<u8>, kind: [u8; 4]) {
    let len = p.len();
    let mut points = vec![0, len.saturating_sub(1)];
    if kind == CASEMAP {
        points.extend(casemap_points(p));
    }
    let mut at = if !points.is_empty() && rng.n(3) == 0 {
        points[rng.n(points.len())]
    } else {
        rng.n(len.max(1))
    };
    if kind == IANA && rng.n(2) == 0 {
        if let Some((start, n)) = iana_ids(p) {
            if n >= 8 {
                at = start + 8 * rng.n(n / 8) + rng.n(8);
                if rng.n(4) == 0 {
                    // Rewrite one whole id: empty, short, uppercase, interior NUL.
                    let id = start + 8 * ((at - start) / 8);
                    let forms: [&[u8; 8]; 8] = [
                        b"\0\0\0\0\0\0\0\0",
                        b"a\0\0\0\0\0\0\0",
                        b"ab\0\0\0\0\0\0",
                        b"Abcde\0\0\0",
                        b"ab\0cd\0\0\0",
                        b"abcdefgh",
                        b"a1b2c3\0\0",
                        b"ab-cd\0\0\0",
                    ];
                    p[id..id + 8].copy_from_slice(forms[rng.n(forms.len())]);
                    return;
                }
            }
        }
    }
    match rng.n(10) {
        0 => p.truncate(rng.n(len + 1)),
        1 => {
            for _ in 0..1 + rng.n(9) {
                p.push(rng.byte());
            }
        }
        2 => {
            let at = rng.n(len + 1);
            let stuff: Vec<u8> = match rng.n(4) {
                0 => vec![0x80],
                1 => vec![0x80, 0x80],
                2 => vec![0xff, 0xff, 0xff, 0xff, 0x0f],
                _ => (0..1 + rng.n(4)).map(|_| rng.byte()).collect(),
            };
            p.splice(at..at, stuff);
        }
        3 => {
            if len > 0 {
                let a = rng.n(len);
                let b = (a + 1 + rng.n(16)).min(len);
                p.drain(a..b);
            }
        }
        4 => {
            // Re-encode the varint at a header point with more bytes. Postcard
            // accepts a long encoding up to the type's byte limit.
            let at = at.min(len.saturating_sub(1));
            if len > 0 && p[at] < 128 {
                let extra = 1 + rng.n(4);
                let v = p[at];
                let mut long = vec![v | 0x80];
                for _ in 1..extra {
                    long.push(0x80);
                }
                long.push(0);
                p.splice(at..=at, long);
            }
        }
        _ => edit_bytes(rng, p, at),
    }
}

fn mutate(rng: &mut Rng, base: &Wire) -> Vec<u8> {
    let mut w = base.clone();
    let mut raw = vec![];
    for _ in 0..1 + rng.n(3) {
        match rng.n(20) {
            0..=6 => {
                if let Some(i) = w.payload_of(IANA) {
                    edit_payload(rng, &mut w.payloads[i], IANA);
                }
            }
            7..=13 => {
                if let Some(i) = w.payload_of(CASEMAP) {
                    edit_payload(rng, &mut w.payloads[i], CASEMAP);
                }
            }
            14 => {
                if !w.payloads.is_empty() {
                    let i = rng.n(w.payloads.len());
                    let p = &mut w.payloads[i];
                    edit_payload(rng, p, [0; 4]);
                }
            }
            15 | 16 => {
                // Marker rows: the two open payloads half of the time.
                let target = match rng.n(4) {
                    0 => Some(IANA),
                    1 => Some(CASEMAP),
                    _ => None,
                };
                let mi = match target {
                    Some(h) => w.markers.iter().position(|m| m.hash == h),
                    None => (!w.markers.is_empty()).then(|| rng.n(w.markers.len())),
                };
                let Some(mi) = mi else { continue };
                let np = u64::try_from(w.payloads.len()).unwrap();
                match rng.n(10) {
                    0 => {
                        w.markers.remove(mi);
                    }
                    1 => w.markers[mi].entries.clear(),
                    2 => {
                        if let Some(e) = w.markers[mi].entries.first_mut() {
                            e.2 = np + u64::try_from(rng.n(3)).unwrap();
                        }
                    }
                    3 => {
                        if let Some(e) = w.markers[mi].entries.first_mut() {
                            e.2 = u64::try_from(rng.n(w.payloads.len())).unwrap();
                        }
                    }
                    4 => w.markers[mi].singleton ^= true,
                    5 => {
                        w.markers[mi].checksum = match w.markers[mi].checksum {
                            Some(_) => None,
                            None => Some(rng.next()),
                        }
                    }
                    6 => {
                        // A second marker with the same hash. The provider keeps the last.
                        let mut copy = w.markers[mi].clone();
                        if let Some(e) = copy.entries.first_mut() {
                            e.2 = u64::try_from(rng.n(w.payloads.len().max(1))).unwrap();
                        }
                        let at = rng.n(w.markers.len() + 1);
                        w.markers.insert(at, copy);
                    }
                    7 => {
                        let j = rng.n(w.markers.len());
                        w.markers.swap(mi, j);
                    }
                    8 => {
                        if let Some(e) = w.markers[mi].entries.first_mut() {
                            e.0 = [&b"und"[..], b"en", b"", b"root", b"und\0"][rng.n(5)].to_vec();
                        }
                    }
                    _ => {
                        let m = &mut w.markers[mi];
                        m.hash[rng.n(4)] ^= 1 << rng.n(8);
                    }
                }
            }
            17 => {
                // Drop a run of markers: formatters then miss data.
                if !w.markers.is_empty() {
                    let a = rng.n(w.markers.len());
                    let b = (a + 1 + rng.n(8)).min(w.markers.len());
                    w.markers.drain(a..b);
                }
            }
            _ => raw.push(rng.next()),
        }
    }
    let mut blob = w.encode();
    for r in raw {
        let len = blob.len();
        let mut rr = Rng(r | 1);
        let at = rr.n(len);
        edit_bytes(&mut rr, &mut blob, at);
    }
    blob
}

thread_local!(static GUARDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

fn guarded<T: std::fmt::Debug>(f: impl FnOnce() -> T) -> String {
    GUARDED.with(|g| g.set(true));
    let result = catch_unwind(AssertUnwindSafe(f));
    GUARDED.with(|g| g.set(false));
    match result {
        Ok(v) => format!("{v:?}"),
        Err(_) => "panic".into(),
    }
}

// A fixed set of calls on an opened catalogue. The case strings reach the
// trie's fast and small paths, exceptions (final sigma, dotted I,
// ligatures, title-case digraphs) and the Lithuanian and Turkic contexts.
fn calls(cat: &mut IntlCatalogue, full: bool, out: &mut String) {
    for (loc, text) in [
        ("en", "Abc ß ǅ ﬃ ΣΑΣ İi"),
        ("tr", "Iıİi ǈ"),
        ("lt", "Ì i\u{307}x"),
        ("el", "Όσος"),
        ("az", "\u{10400}\u{1e900}\u{1f600}"),
    ] {
        let up = guarded(|| cat.to_locale_upper_case(loc, text));
        let low = guarded(|| cat.to_locale_lower_case(loc, text));
        write!(out, " {up} {low}").unwrap();
    }
    let zone = |z: &str| DateTimeOptions {
        date_style: Some(StyleLength::Medium),
        time_style: Some(StyleLength::Short),
        time_zone: Some(z.into()),
    };
    let r = guarded(|| cat.format_datetime("en", &zone("America/New_York"), 1_700_000_000_000));
    write!(out, " {r}").unwrap();
    if !full {
        return;
    }
    for (loc, opts) in [
        ("en", DateTimeOptions::default()),
        ("ja-u-ca-japanese", zone("Asia/Tokyo")),
        ("fr", DateTimeOptions { date_style: None, time_style: Some(StyleLength::Full), time_zone: Some("Europe/Paris".into()) }),
        ("de", DateTimeOptions { date_style: Some(StyleLength::Full), time_style: None, time_zone: None }),
        ("ar-u-hc-h23", DateTimeOptions { date_style: Some(StyleLength::Short), time_style: Some(StyleLength::Long), time_zone: None }),
    ] {
        let v = guarded(|| cat.validate_datetime_options(loc, &opts));
        let r = guarded(|| cat.format_datetime(loc, &opts, -86_400_123));
        write!(out, " {v} {r}").unwrap();
    }
    let cur = NumberOptions {
        style: NumberStyle::Currency { code: "EUR".into(), display: CurrencyDisplay::Symbol },
        ..NumberOptions::default()
    };
    for (loc, opts) in [
        ("en", NumberOptions::default()),
        ("hi-u-nu-deva", NumberOptions { style: NumberStyle::Percent, ..NumberOptions::default() }),
        ("de", cur),
    ] {
        let r = guarded(|| cat.format_number(loc, &opts, -1234.5));
        write!(out, " {r}").unwrap();
    }
    let p = guarded(|| cat.select_plural("ru", PluralKind::Cardinal, 3.0));
    let o = guarded(|| cat.select_plural("en", PluralKind::Ordinal, 22.0));
    let l = guarded(|| cat.format_list("es", ListKind::Disjunction, ListWidth::Short, &["a", "b", "c"]));
    let t = guarded(|| {
        cat.format_relative_time("en", RelativeUnit::Day, RelativeWidth::Long, RelativeNumeric::Auto, -1.0)
    });
    write!(out, " {p} {o} {l} {t} {:?} {}", cat.cache_len(), cat.formatter_builds()).unwrap();
}

fn main() {
    // Panics inside a guarded call are answers. Report any other panic.
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !GUARDED.with(std::cell::Cell::get) {
            default(info);
        }
    }));
    let compare = std::env::args().nth(1).as_deref() == Some("compare");
    let count: usize = std::env::var("INTL_CASES").map_or(1_000_000, |v| v.parse().unwrap());
    let dir = std::path::PathBuf::from(std::env::var("INTL_DATA").unwrap());
    let assets: Vec<(String, Wire)> = ["minimal.bin", "pruned.bin", "calendars.bin"]
        .iter()
        .map(|name| {
            let blob = std::fs::read(dir.join(name)).unwrap();
            let wire = Wire::parse(&blob);
            assert_eq!(wire.encode(), blob, "{name} must re-encode byte for byte");
            (name.to_string(), wire)
        })
        .collect();
    // INTL_SEED (hex) draws another stream; the check uses the default.
    let seed = std::env::var("INTL_SEED").map_or(0xb10b_5eed_0006_c0de, |v| u64::from_str_radix(&v, 16).unwrap());
    let mut rng = Rng(seed);
    let mut input = io::BufReader::new(io::stdin().lock());
    let mut output = io::BufWriter::new(io::stdout().lock());
    let mut expected = String::new();
    let (mut opened, mut decoded, mut differ) = (0usize, 0usize, 0usize);
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    // INTL_FROM replays from one case: earlier blobs are generated, not run.
    let from: usize = std::env::var("INTL_FROM").map_or(0, |v| v.parse().unwrap());
    // INTL_LIST (a file of case numbers, one per line) runs only those
    // cases; INTL_STOP ends a comparison at its first difference.
    let list: Option<std::collections::BTreeSet<usize>> = std::env::var("INTL_LIST").ok().map(|path| {
        std::fs::read_to_string(path).unwrap().split_whitespace().map(|v| v.parse().unwrap()).collect()
    });
    let stop = std::env::var("INTL_STOP").is_ok();
    for i in 0..count {
        // Most cases use the small asset; every 16th uses a full one.
        let which = if i % 16 == 5 { 1 + (i / 16) % 2 } else { 0 };
        let blob = mutate(&mut rng, &assets[which].1);
        if i < from || list.as_ref().is_some_and(|l| !l.contains(&i)) {
            continue;
        }
        if std::env::var("INTL_DUMP").is_ok_and(|v| v == i.to_string()) {
            std::fs::write(dir.join(format!("provider-case-{i}.bin")), &blob).unwrap();
            eprintln!("case {i} from {}", assets[which].0);
            return;
        }
        let clock = std::time::Instant::now();
        let mut answer = format!("{i} {}", assets[which].0);
        let provider = guarded(|| {
            PostcardBlobProvider::from_bytes(&blob).map(|p| (p.marker_count(), p.unique_payload_count()))
        });
        if provider.starts_with("Ok") {
            decoded += 1;
        }
        write!(answer, " {provider}").unwrap();
        GUARDED.with(|g| g.set(true));
        let open = catch_unwind(AssertUnwindSafe(|| IntlCatalogue::from_postcard(&blob)));
        GUARDED.with(|g| g.set(false));
        let open_class = match open {
            Ok(Ok(mut cat)) => {
                opened += 1;
                answer.push_str(" Ok");
                calls(&mut cat, which != 0 || i % 7 == 0, &mut answer);
                "ok".to_string()
            }
            Ok(Err(e)) => {
                write!(answer, " Err({e:?})").unwrap();
                e.chars().take(48).collect()
            }
            Err(_) => {
                answer.push_str(" panic");
                "panic".to_string()
            }
        };
        if std::env::var("INTL_TIME").is_ok() {
            eprintln!("case {i} {:?} {}", clock.elapsed(), &answer[..answer.len().min(90)]);
        }
        *kinds.entry(open_class).or_default() += 1;
        answer.push('\n');
        if compare {
            expected.clear();
            input.read_line(&mut expected).unwrap();
            if expected != answer {
                differ += 1;
                if differ <= 40 {
                    let path = dir.join(format!("provider-diff-{i}.bin"));
                    std::fs::write(&path, &blob).unwrap();
                    eprintln!("case {i} differs ({})\n  Rust {}  K    {}", path.display(), expected, answer);
                }
                if stop {
                    println!("{i} differs");
                    std::process::exit(1);
                }
            }
        } else {
            output.write_all(answer.as_bytes()).unwrap();
        }
    }
    if compare {
        assert!(input.fill_buf().unwrap().is_empty());
        for (k, n) in &kinds {
            eprintln!("open class {n:>8} {k}");
        }
        println!("{count} {decoded} {opened} {differ}");
        if differ != 0 {
            std::process::exit(1);
        }
    }
}
