include!("cases.rs");
include!(env!("POSITION"));

fn check_position(doc: &[u8], at: usize) {
    let (line, column) = translate_position(doc, at);
    let actual = k::base_toml_position(doc, at as u32).unwrap();
    assert_eq!((actual >> 32, actual as u32), (line as u64, column as u32), "{doc:?} at {at}");
}
use toml::de::{DeTable, DeValue};
use toml::Spanned;

mod k {
    include!(env!("BINDINGS"));
}

struct Tape<'a> {
    e: &'a [u32],
    t: &'a [u8],
    sorted: bool,
}
impl Tape<'_> {
    fn check(&self, n: usize, d: &Spanned<DeValue>, v: &Value) -> bool {
        let r = &self.e[n..n + 13];
        let mut view = [0; 12];
        if !k::base_toml_view(self.e, n as u32, 0, &mut view).unwrap()
            || (view[5] as usize..view[6] as usize) != d.span()
        {
            return false;
        }
        let (tag, extra, bits, string) = fields(v);
        let got = r[8] as u64 | (r[9] as u64) << 32;
        if r[7] != extra
            || (if tag == 1 || tag == 5 {
                false
            } else if tag == 8 && f64::from_bits(bits).is_nan() {
                !f64::from_bits(got).is_nan()
            } else {
                bits != got
            })
        {
            return false;
        }
        let mut child = r[10] as usize;
        let mut last = 0;
        match (d.get_ref(), v) {
            (DeValue::Table(t), Value::Table(x)) => {
                if !(1..=4).contains(&r[0]) || x.len() != t.len() || r[8] as usize != x.len() {
                    return false;
                }
                for (key, src) in t.iter() {
                    let name: &str = key.get_ref().as_ref();
                    let at = k::base_toml_get(self.e, self.t, n as u32, name.as_bytes()).unwrap()
                        as usize;
                    if at == 0 || self.e[at + 1] as usize != n || (self.sorted && child != at) {
                        return false;
                    }
                    let a = self.e[at + 2] as usize;
                    if (a..self.e[at + 3] as usize) != key.span()
                        || &self.t[a..a + self.e[at + 4] as usize] != name.as_bytes()
                        || !self.check(at, src, &x[name])
                    {
                        return false;
                    }
                    if child == 0 || (!self.sorted && child <= last) {
                        return false;
                    }
                    last = child;
                    child = self.e[child + 11] as usize;
                }
            }
            (DeValue::Array(a), Value::Array(x)) => {
                if !matches!(r[0], 5 | 6) || a.len() != x.len() || r[8] as usize != x.len() {
                    return false;
                }
                for (src, v) in a.iter().zip(x) {
                    if child <= last
                        || self.e[child + 1] as usize != n
                        || self.e[child + 2..child + 5] != [0; 3]
                        || !self.check(child, src, v)
                    {
                        return false;
                    }
                    last = child;
                    child = self.e[child + 11] as usize;
                }
            }
            _ => {
                if tag != r[0] {
                    return false;
                }
                let a = r[5] as usize;
                if tag == 14 && &self.t[a..a + extra as usize] != string.as_bytes() {
                    return false;
                }
            }
        }
        child == 0 && last == r[12] as usize
    }
}
fn compare(name: &str, s: &[u8]) -> bool {
    let mut e = vec![u32::MAX; 16 * (s.len() + 2)];
    let mut t = vec![0xab; s.len()];
    let expected = answer(s);
    if let Ok(doc) = std::str::from_utf8(s) {
        match doc.parse::<toml::Table>() {
            Ok(table) => assert_eq!(
                toml::to_string(&table).unwrap(),
                toml::to_string(expected.as_ref().unwrap()).unwrap(),
                "{name}"
            ),
            Err(e) => assert_eq!(e, toml::from_str::<Value>(doc).unwrap_err(), "{name}"),
        }
    }
    let tree = expected.as_ref().ok().map(|_| {
        let root = DeTable::parse(std::str::from_utf8(s).unwrap()).unwrap();
        Spanned::new(root.span(), DeValue::Table(root.into_inner()))
    });
    for sorted in [false, true] {
        let parse = if sorted {
            k::base_toml_sorted
        } else {
            k::base_toml
        };
        let actual = parse(s, &mut e, &mut t).unwrap_or_else(|err| panic!("{name} {err:?}"));
        let same = match &expected {
            Ok(v) => {
                actual > 0
                    && e[6] as usize == s.len()
                    && Tape {
                        e: &e[..actual as usize],
                        t: &t,
                        sorted,
                    }
                    .check(0, tree.as_ref().unwrap(), v)
            }
            Err(want) => {
                if let Ok(doc) = std::str::from_utf8(s) {
                    let err = toml::from_str::<Value>(doc).unwrap_err();
                    assert_eq!(
                        err.span(),
                        (e[0] != 107).then_some(e[1] as usize..(e[1] + e[2]) as usize),
                        "{name} {doc:?}"
                    );
                    let mut out = vec![0; doc.len() * 3 + 512];
                    if let Some(span) = err.span() {
                        check_position(s, span.start);
                        check_position(s, span.end);
                        let n = k::base_toml_context(s, e[1], e[2], &mut out).unwrap() as usize;
                        let display = err.to_string();
                        let prefix = display.strip_suffix('\n').unwrap().strip_suffix(err.message()).unwrap();
                        assert_eq!(&out[..n], prefix.as_bytes(), "{name} {doc:?}");
                    }
                    for (full, expected_text) in
                        [(false, err.message().to_owned()), (true, err.to_string())]
                    {
                        let n = k::base_toml_diagnostic(s, &e, full, &mut out).unwrap() as usize;
                        assert_eq!(
                            &out[..n],
                            expected_text.as_bytes(),
                            "{name} {doc:?} got {:?} want {expected_text:?}",
                            String::from_utf8_lossy(&out[..n])
                        );
                    }
                }
                actual == *want
            }
        };
        assert!(
            same,
            "{name} sorted={sorted} got {actual} expected {:?}, input {:?}",
            expected.as_ref().map(|_| 0),
            String::from_utf8_lossy(&s[..s.len().min(200)])
        );
    }
    expected.is_ok()
}
fn real_files(root: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in root.read_dir().unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let ty = entry.file_type().unwrap();
        if ty.is_dir() && entry.file_name() != "target" && entry.file_name() != ".git" {
            real_files(&path, files);
        } else if ty.is_file() && path.extension().is_some_and(|e| e == "toml") {
            files.push(path);
        }
    }
}
// Generate collisions deliberately. A one-byte edit rarely creates both
// a deferred numeric error and a second spelling of the same key.
fn extensions(count: usize) {
    let mut valid = 0;
    for seed in 0..count {
        let mut state = seed;
        let mut pick = |width| {
            let choice = state % width;
            state /= width;
            choice
        };
        let number = ["1e999", "-1e400", "0x", "9223372036854775808", "1e308",
                      "1.0", "17", "-0.0", "+inf", "1_0e+999", "0o", "1.7976931348623159e308"][pick(12)];
        let shape = pick(8);
        let (first, later) = [("a","a"), ("a","'a'"), ("\"\\u0061\"","a"),
                              ("'é'","\"\\u00e9\""), ("a","other")][pick(5)];
        let nl = ["\n", "\r\n", " # tag\n"][pick(3)];
        let dot = [".", " . ", "\t.\t"][pick(3)];
        let n = state;
        let left = format!("{first}={number}");
        let key = format!("{later}{dot}b{n}");
        let doc = match shape {
            0 => format!("{left}{nl}{key}=1"),
            1 => format!("{left}{nl}[{key}]"),
            2 => format!("{left}{nl}[[{key}]]"),
            3 => format!("x{n}={{{left}, {key}=1}}"),
            4 => format!("t.{left}{nl}t.{key}=true"),
            5 => format!("[[t]]{nl}{left}{nl}[t.{key}]"),
            6 => format!("x=17{nl}{left}{nl}{key}=1"),
            _ => format!("t=[{{{left}, {key}=17}}]"),
        };
        valid += usize::from(compare("extension", doc.as_bytes()));
    }
    println!("extension cases {count} valid {valid} mismatch 0");
}
fn main() {
    for &(doc, at) in CASES {
        check_position(doc, at);
    }
    let count = std::env::args().nth(1).unwrap().parse().unwrap();
    extensions(count);
    for (group, cases) in [
        ("fixtures", fixtures()),
        ("edges", boundaries()),
        ("fuzz", fuzz(count)),
        ("edits", corpus_fuzz(500000)),
    ] {
        let valid = cases.iter().filter(|(name, s)| compare(name, s)).count();
        println!("{group} cases {} valid {valid} mismatch 0", cases.len());
    }
    let mut files = Vec::new();
    real_files(
        std::path::Path::new(&std::env::var("RUST_TREE").unwrap()),
        &mut files,
    );
    files.sort();
    let valid = files
        .iter()
        .filter(|p| compare(p.to_str().unwrap(), &std::fs::read(p).unwrap()))
        .count();
    println!("Rust tree cases {} valid {valid} mismatch 0", files.len());
}
