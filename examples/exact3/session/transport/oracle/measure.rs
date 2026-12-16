mod paths_host;
use std::ffi::OsStr;
use std::hint::black_box;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

mod adapted {
    include!("directories_adapter.rs");
}
use ses_bindings as k;

fn next(seed: &mut u64) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as usize
}

fn generate(seed: &mut u64) -> Vec<u8> {
    let parts: &[&[u8]] = &[
        b".", b"..", b"tmp", b"/", b"//", b"x", b".exact", b".x", b"\0", b"\xff", b"\n", b"",
    ];
    let mut raw = vec![];
    for _ in 0..next(seed) % 10 {
        raw.extend(parts[next(seed) % parts.len()]);
        if next(seed) % 2 == 0 {
            raw.push(b'/')
        }
    }
    raw
}

fn path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

fn generated() {
    let mut seed = 0x5e5510;
    let mut matched = 0;
    let mut count = 0;
    for _ in 0..1_000_000 {
        let a = generate(&mut seed);
        let mut b = generate(&mut seed);
        if next(&mut seed) % 3 == 0 {
            b.splice(0..0, a.iter().copied());
        }
        let expected = path(&b).starts_with(path(&a));
        assert_eq!(k::ses_under_root(&a, &b).unwrap(), expected, "{a:?} {b:?}");
        matched += expected as usize;
        let abs = path(b"/base").join(path(&b));
        let raw = abs.as_os_str().as_bytes();
        let mut result = PathBuf::from("/resolved");
        for part in abs.components().skip(1) {
            if part == Component::ParentDir {
                result.pop();
            } else {
                result.push(part);
            }
        }
        let mut buf = [0; 160];
        let n = k::ses_destination(raw, 1, b"/resolved", &mut buf).unwrap();
        assert_eq!(
            path(&buf[..n as usize]).as_os_str(),
            result.as_os_str(),
            "{abs:?}"
        );
        let mut tmp = [0; 256];
        let n = k::ses_default_dir(&a, &b, &mut tmp).unwrap();
        let original = exact_session::root_and_digest(path(&a), &b);
        assert_eq!(&tmp[..n as usize], original.as_os_str().as_bytes(), "{a:?}");
        count += 1;
    }
    println!("{count} {matched}");
}

fn fixtures() -> Vec<PathBuf> {
    let mut seed = 42;
    (0..256)
        .map(|i| {
            let mut bytes = b"transport-absent-".to_vec();
            bytes.extend((0..i).map(|_| b'a' + (next(&mut seed) % 26) as u8));
            PathBuf::from(std::ffi::OsString::from_vec(bytes))
        })
        .collect()
}

fn measure(f: fn(&Path) -> PathBuf, paths: &[PathBuf], answers: &[PathBuf]) -> u128 {
    let start = Instant::now();
    for _ in 0..32 {
        for (p, want) in paths.iter().zip(answers) {
            assert_eq!(black_box(f(black_box(p))).as_os_str(), want.as_os_str());
        }
    }
    start.elapsed().as_nanos()
}

fn main() {
    let side = std::env::args().nth(1).unwrap();
    if side == "host" {
        return paths_host::compare();
    }
    if side == "generated" {
        return generated();
    }
    let paths = fixtures();
    let answers: Vec<_> = paths.iter().map(|p| exact_session::socket(p)).collect();
    let rust = || measure(exact_session::socket, &paths, &answers);
    let laser = || measure(adapted::socket, &paths, &answers);
    for i in 0..9 {
        match side.as_str() {
            "rust" => {
                rust();
            }
            "k" => {
                laser();
            }
            _ => {
                let (r, k) = if i % 2 == 0 {
                    (rust(), laser())
                } else {
                    let k = laser();
                    (rust(), k)
                };
                println!("{r} {k} {}", rust());
            }
        }
    }
}
