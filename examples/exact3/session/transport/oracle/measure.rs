mod paths_host;
#[cfg(not(transport_bench))]
mod witness {
    use crate::adapted;
    use exact_session as reference;
    include!("witness.rs");
}
mod walk;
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

fn compare_pages(a: &[u8], b: &[u8], step: usize) -> bool {
    let mut scan = k::SesTransportRoot::default();
    let mut choice = k::SesRootCheck::default();
    let done = k::SesCompletion::default();
    for _ in 0..=a.len() + b.len() + 1 {
        let x = &a[scan.left.at as usize..];
        let y = &b[scan.right.at as usize..];
        let u = step.min(x.len());
        let v = (1 + step % 3).min(y.len());
        match k::ses_transport_root_step(
            &mut scan,
            &mut choice,
            &done,
            &x[..u],
            &y[..v],
            u == x.len(),
            v == y.len(),
        )
        .unwrap()
        {
            1 => {
                assert_eq!(choice.request.op, 0, "{a:?} {b:?}");
                return choice.contained;
            }
            2 => continue,
            3 => {
                let ticket = choice.request;
                assert_eq!(ticket.op, 3, "{a:?} {b:?}");
                // Complete independent copies of this miss with a hit,
                // another miss and a failed lookup carrying matching bytes.
                for (root, status) in [(b, 0), (a, 0), (b, 1)] {
                    let mut state = choice;
                    let mut cursor = scan;
                    let reply = k::SesCompletion {
                        session: ticket.session,
                        epoch: ticket.epoch,
                        serial: ticket.serial,
                        resource: ticket.resource,
                        status,
                        ..Default::default()
                    };
                    let answer = k::ses_transport_root_step(
                        &mut cursor,
                        &mut state,
                        &reply,
                        root,
                        b,
                        true,
                        true,
                    )
                    .unwrap();
                    let expected = status == 0 && path(b).starts_with(path(root));
                    assert_eq!(
                        (answer, state.contained, state.request.op),
                        (expected as u32, expected, 0),
                        "{a:?} {b:?} {root:?} {status}"
                    );
                }
                return false;
            }
            code => panic!("unexpected {code} at {a:?} {b:?}"),
        }
    }
    panic!("no progress at {a:?} {b:?}")
}

fn generated() {
    let mut seed = 0x5e5510;
    let mut cases = walk::Cases::default();
    let mut fallback = 0;
    let mut matched = 0;
    let mut count = 0;
    for _ in 0..1_000_000 {
        let a = generate(&mut seed);
        let mut b = generate(&mut seed);
        if next(&mut seed) % 3 == 0 {
            b.splice(0..0, a.iter().copied());
        }
        cases.check(count);
        // An embedded NUL always rejects canonicalization with InvalidInput.
        let mut bad = vec![0];
        bad.extend_from_slice(&a);
        let bad = path(&bad);
        assert_eq!(
            bad.canonicalize().unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput
        );
        assert_eq!(
            adapted::socket(bad).as_os_str(),
            exact_session::socket(bad).as_os_str(),
            "{count} {bad:?}"
        );
        fallback += 1;
        let expected = path(&b).starts_with(path(&a));
        assert_eq!(k::ses_under_root(&a, &b).unwrap(), expected, "{a:?} {b:?}");
        assert_eq!(
            compare_pages(&a, &b, 1 + next(&mut seed) % 7),
            expected,
            "{a:?} {b:?}"
        );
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
        let n = k::ses_root(&a, &mut tmp).unwrap() as usize;
        assert_eq!(
            &tmp[..n],
            path(&a).join(".exact").as_os_str().as_bytes(),
            "{a:?}"
        );
        let n = k::ses_ignore(&a, &mut tmp).unwrap() as usize;
        assert_eq!(
            &tmp[..n],
            path(&a).join(".gitignore").as_os_str().as_bytes(),
            "{a:?}"
        );
        let n = k::ses_id(&a, &mut tmp).unwrap() as usize;
        assert_eq!(&tmp[..n], exact_session::hash_name(&a).as_bytes(), "{a:?}");
        assert_eq!(
            adapted::socket_at(path(&a)).as_os_str(),
            exact_session::socket_at(path(&a)).as_os_str(),
            "{a:?}"
        );
        let cut = next(&mut seed) % (a.len() + 1);
        let h = k::ses_socket_feed(true, 0, &a[..cut]).unwrap();
        let h = k::ses_socket_feed(false, h, &a[cut..]).unwrap();
        let n = k::ses_socket(h, &b, &mut tmp).unwrap() as usize;
        let orig = exact_session::socket_at(path(&a));
        assert_eq!(
            &tmp[..n],
            path(&b)
                .join(orig.file_name().unwrap())
                .as_os_str()
                .as_bytes(),
            "{a:?} {b:?}"
        );
        assert!(k::ses_directory_page(&a, &mut tmp[..a.len()]).unwrap());
        assert_eq!(&tmp[..a.len()], &a);
        let as_name = |r: std::io::Result<PathBuf>| {
            r.map(|p| p.into_os_string())
                .map_err(|e| (e.kind(), e.to_string(), e.raw_os_error()))
        };
        assert_eq!(
            as_name(adapted::absolute(path(&a))),
            as_name(std::path::absolute(path(&a))),
            "{a:?}"
        );
        count += 1;
    }
    println!(
        "{count} {matched} {fallback} {} {} {} {} {}",
        cases.root, cases.partial, cases.full, cases.denied, cases.missing
    );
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
    #[cfg(not(transport_bench))]
    if matches!(side.as_str(), "host" | "generated" | "proof") {
        witness::compare();
        if side == "proof" {
            return;
        }
    }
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
