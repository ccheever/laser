mod k {
    include!("abi/link.rs");
}
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
#[derive(Debug)]
enum Failure {
    Environment(String),
}
impl From<String> for Failure {
    fn from(s: String) -> Self {
        Self::Environment(s)
    }
}
fn strings(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}
mod catalogue {
    include!("target.rs");
    pub fn read(_simulator: bool) -> super::Result<std::path::PathBuf> {
        Ok(super::root())
    }
}
thread_local! {static ROOT:std::cell::RefCell<PathBuf>=std::cell::RefCell::default();}
fn root() -> PathBuf {
    ROOT.with_borrow(Clone::clone)
}
mod original {
    include!("settings.rs");
}

fn compare_paths(i: u32, x: u32) {
    let names = [
        "",
        "/",
        "//",
        "./",
        "../dir",
        "/usr",
        "trailing///",
        "a=b",
        "a\0b",
        "\n",
        "😀",
        "é",
        "..",
        "x//y",
        "\\",
        "//root/",
    ];
    let name = |shift: u32| names[(x as usize >> shift) & 15];
    let mut raw = x.to_le_bytes().to_vec();
    if i % 9 == 0 {
        raw.clear();
    }
    raw.extend(name(4).as_bytes());
    let root_path = PathBuf::from(std::ffi::OsString::from_vec(raw));
    ROOT.set(root_path.clone());
    let dir = name(8);
    let piece = format!("{}{}", name(12), x);
    let sim = i & 1 != 0;
    let mut dst = [0; 512];
    let want = original::catalogue_archive(sim, dir, &piece).unwrap();
    let n = k::at_link_catalogue_archive(
        root_path.as_os_str().as_bytes(),
        dir.as_bytes(),
        piece.as_bytes(),
        sim,
        &mut dst,
    )
    .unwrap();
    assert_eq!(
        &dst[..n as usize],
        want.as_os_str().as_bytes(),
        "{i} {root_path:?} {dir:?} {piece:?}"
    );
    let out = Path::new(name(16));
    let sdk = name(20);
    for link in [true, false] {
        let mut expected = vec![];
        if link {
            original::link_paths(&mut expected);
        } else {
            original::source_paths(&mut expected, out, sdk);
        }
        let mut ends = vec![0; expected.len()];
        let n = k::at_link_path_args(
            link,
            root_path.to_string_lossy().as_bytes(),
            out.to_string_lossy().as_bytes(),
            sdk.as_bytes(),
            &mut ends,
            &mut dst,
        )
        .unwrap();
        let mut pos = 0;
        for (end, arg) in ends.into_iter().zip(expected) {
            assert_eq!(
                &dst[pos..end as usize],
                arg.as_bytes(),
                "{i} {link} {root_path:?} {sdk:?}"
            );
            pos = end as usize + 1;
        }
        assert_eq!(n as usize + 1, pos);
    }
    ROOT.set(PathBuf::new());

    let mut text = format!(
        "{}{}{}{}",
        name(24),
        char::from(i as u8),
        char::from((x >> 24) as u8),
        x
    );
    if i % 65537 == 0 {
        text = " ".repeat(65535) + "😀\n\0";
    }
    if i % 17 == 1 {
        text.clear();
    }
    fs::BODY.set(text.clone());
    let expected = original::list_fixtures(Path::new("app")).unwrap();
    let mut got = vec![];
    let mut scratch = vec![0; 2 + 6 * (text.len() + 64).min(65536)];
    let mut buffer = vec![0; scratch.len() + 128];
    let mut job = [0; 3];
    loop {
        let n = k::at_link_read(&mut job, &mut dst).unwrap();
        let token = job[1];
        let file = std::str::from_utf8(&dst[..n as usize]).unwrap();
        let data = fs::read_to_string(Path::new("app").join(file)).unwrap();
        let next = k::at_link_read_done(&mut job, token, true).unwrap();
        let mut rest = data.as_str();
        let mut first = true;
        loop {
            let n = rest.floor_char_boundary(if data.len() > 512 {
                65536
            } else {
                4 + (x as usize % 8)
            });
            let (part, tail) = rest.split_at(n);
            let len = k::at_link_fixture_part(
                token,
                first,
                tail.is_empty(),
                part.as_bytes(),
                &mut scratch,
                &mut buffer,
            )
            .unwrap();
            assert!(len > 0, "{i} {token} {part:?}");
            got.extend_from_slice(&buffer[..len as usize]);
            if tail.is_empty() {
                break;
            }
            rest = tail;
            first = false;
        }
        if next == 2 {
            break;
        }
        assert_eq!(next, 1);
    }
    assert_eq!(got, expected.as_bytes(), "{i} {text:?}");
}
type Result<T> = std::result::Result<T, Failure>;
mod fs {
    thread_local! {pub static BODY:std::cell::RefCell<String>=std::cell::RefCell::default();}
    pub fn read_to_string(path: std::path::PathBuf) -> std::io::Result<String> {
        let mut s = BODY.with_borrow(Clone::clone);
        s.push_str(path.to_str().unwrap());
        Ok(s)
    }
    thread_local! {pub static INPUT:std::cell::RefCell<Vec<u8>>=std::cell::RefCell::default();}
    pub fn read(path: &std::path::Path) -> std::io::Result<Vec<u8>> {
        assert_eq!(path.to_str(), Some("sdk/SDKSettings.json"));
        Ok(INPUT.take())
    }
}

fn case(i: u32, x: u32) -> Vec<u8> {
    // Exercise every byte at every offset, including malformed UTF-8
    // and non-JSON tags. Interleave this with the grammar cases.
    if i % 2 == 0 && i / 2 < 18432 {
        let k = i / 2;
        let form = [
            r#"{"Version":"27.1"}"#,
            r#"{"x":"2"}"#,
            r#"["2"]"#,
            r#"{"x":[1,2]}"#,
        ][k as usize % 4];
        let mut data = form.as_bytes().to_vec();
        let pos = (k as usize / 1024) % data.len();
        data[pos] = (k / 4) as u8;
        return data;
    }
    let key = ["Version", r#"Ve\u0072sion"#, "version", "😀", ""][((x >> 8) % 5) as usize];
    let indent = ["", " ", "\n  ", "\r\n", "\t"][((x >> 14) % 5) as usize];
    let mut s = match i % 26 {
        0 => format!(r#"{{"{key}":"{x}.1"}}"#),
        1 => format!(r#"{{"Version":"27.{x}.0","meta":{{"v":[null,true,false,{x}]}}}}"#),
        2 => format!(r#"{{"Version":{x}}}"#),
        3 => format!(r#"{{"Version":{x}.125}}"#),
        4 => format!(r#"{{"Version":"27.1","{key}":"{x}"}}"#),
        5 => format!(r#"{{"Version":"\u0032{x}"}}"#),
        6 => format!(
            r#"{{"Version":{}}}"#,
            [
                "true",
                "false",
                "null",
                "[]",
                "{}",
                "-0.0",
                "1e400",
                "-1e400",
                "5e-324",
                "NaN",
                "Infinity",
                "-Infinity"
            ][(x >> 16) as usize % 12]
        ),
        7 => format!(r#"["{x}"]"#),
        8 => format!(r#"["{x}",false]"#),
        9 => format!(r#"{{"Version": "+{}.+{x}"}}"#, x % 55),
        10 => format!(r#"{{"Version":"{x}"}}x"#),
        11 => format!(r#"{{"Version":"{x}.#","k":"😀"}}"#),
        12 => format!(r#"{{"Version":"{x}","meta":"\uD800"}}"#),
        13 => format!(r#"{{"Version":"{x}.{}",}}"#, x % 2),
        14 => format!(r#"{{"{key}":{{"n":[{x}]}}}}"#),
        15 => format!(r#"{{"Version": "{x}"}}"#),
        16 => format!(r#"{{"Version":"{}.{}"}}"#, x % 28, (x >> 8) % 2),
        17 => format!(r#"{{"Version": "{}", "n": null}}"#, x as i32),
        18 => format!(r#"{{"Version":"{}.0"}}"#, u64::from(x) + 4294967290),
        19 => format!(r#"{{"Version":"{x}" "n":true}}"#),
        20 => format!(
            r#"{{"Version":"{x}","d":{}null{}}}"#,
            "[".repeat((x % 180) as usize),
            "]".repeat((x % 180) as usize)
        ),
        21 => format!(
            r#"{{"Version":"{}"}}"#,
            [
                "",
                ".",
                "27.+",
                "27.",
                "27.0.1",
                "27.1",
                "27.1..",
                "0",
                "4294967295",
                "4294967296",
                "++1",
                "27.01"
            ][(x >> 16) as usize % 12]
        ),
        22 => format!(r#"{{"Version":"{x}"}}"#),
        23 => format!(r#"{{"{key}":"{x}"}}"#),
        24 => format!(r#"{{"Version": "{x}.😀"}}"#),
        _ => format!(r#"{{"unknown": {x}, "Version":"27.1"}}"#),
    }
    .into_bytes();
    if i % 26 == 15 {
        s.truncate(x as usize % s.len());
    }
    if i % 26 == 22 {
        s[12] = 0xff;
    }
    if i % 26 == 23 {
        let j = x as usize % s.len();
        s[j] = (x >> 24) as u8;
    }
    if i % 131071 == 0 {
        s = vec![32; 65536].into_iter().chain(s).collect();
    }
    [indent.as_bytes(), &s].concat()
}
fn main() {
    let count = std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let mut x = 0x986af103u32;
    let mut scratch = Vec::new();
    let mut dst = Vec::new();
    let mut errors = 0;
    let mut compared = 0;
    for i in 0..count {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        compare_paths(i, x);
        let data = case(i, x);
        fs::INPUT.set(data.clone());
        let (success, want) = match original::fold_sdk_source("sdk") {
            Ok(p) => (true, p.to_str().unwrap().to_owned()),
            Err(Failure::Environment(s)) => (
                false,
                s.strip_prefix("sdk/SDKSettings.json: ").unwrap().to_owned(),
            ),
        };
        let mut tag = [0];
        scratch.resize(data.len(), 0);
        dst.resize(256 + data.len(), 0);
        let n = k::at_fold_sdk_source(&data, &mut scratch, &mut tag, &mut dst).unwrap();
        if n <= 0 || (tag[0] <= 2) != success || &dst[..n as usize] != want.as_bytes() {
            if errors < 25 {
                eprintln!(
                    "{i} {:?} {want} vs {n} {:?}",
                    String::from_utf8_lossy(&data).trim_start(),
                    String::from_utf8_lossy(&dst[..n.max(0) as usize])
                );
            }
            errors += 1;
        }
        compared += 1;
    }
    assert_eq!(errors, 0);
    println!("{compared}");
}
