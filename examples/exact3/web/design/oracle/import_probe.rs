use std::collections::BTreeMap;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;
include!("imports_adapter.rs");

struct Reference {
    app: PathBuf,
    source: String,
    imported: BTreeMap<PathBuf, String>,
}
include!("stock_imports.rs");

fn path(seed: &mut u64) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let mut b = Vec::new();
    let n = random(seed) % 9;
    for i in 0..n {
        if i > 0 || random(seed) % 3 == 0 {
            b.push(b'/');
        }
        let piece: &[u8] = match random(seed) % 14 {
            0 => b".",
            1 => b"..",
            2 => b".a",
            3 => b"a!",
            4 => b"a",
            5 => b"",
            6 => b"//",
            7 => b"...",
            8 => b"app.contract",
            9 => b"x\0y",
            10 => "深".as_bytes(),
            11 => b"\xff",
            _ => {
                b.push(random(seed) as u8);
                continue;
            }
        };
        b.extend_from_slice(piece);
    }
    std::ffi::OsString::from_vec(b).into()
}

fn random(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn differential() {
    let mut seed = 0xf1e1dc0ffee;
    let app = Path::new("/nested");
    let entry = app.join("app.contract");
    let mut count = 0;
    for turn in 0..62500 {
        let mut stock = Reference {
            app: app.into(),
            source: "entry".into(),
            imported: BTreeMap::new(),
        };
        let mut rows: Vec<(PathBuf, String)> = Vec::new();
        for n in 0..16 {
            let p = match n {
                2 => rows[1].0.join("."),
                3 => entry.clone(),
                _ => path(&mut seed),
            };
            let text = match random(&mut seed) % 5 {
                0 => String::new(),
                1 => "\0\r\n".into(),
                2 => "深💡".into(),
                _ => format!("source-{turn}-{n}"),
            };
            rows.push((p, text));
        }
        stock.imported = rows.iter().cloned().collect();
        let mut map: Imports = rows.iter().map(|(p, t)| (p, t)).collect();
        let mut paged = (turn < 1024).then(|| {
            let mut other = Imports {
                limit: 4 + turn % 13,
                ..Imports::default()
            };
            for (p, value) in &rows {
                assert!(other.put(None, p, value) >= 0);
            }
            other
        });
        let before = map.clone();
        let expected = stock.source_overlays();
        let observed = overlays(app, &stock.source, &map);
        assert_eq!(observed.len(), expected.len(), "{turn}: {rows:?}");
        for ((p, s), (q, t)) in observed.iter().zip(&expected) {
            assert_eq!((p.as_os_str(), s), (q.as_os_str(), t), "{turn}: {rows:?}");
        }
        for (n, (p, _)) in rows.iter().enumerate() {
            let k = if n % 5 == 0 {
                path(&mut seed)
            } else {
                p.clone()
            };
            let text = if n % 2 == 0 { "edit\n\0" } else { "" };
            let update = stock.replace(&k, text);
            let status = map.put(Some(&entry), &k, text);
            assert_eq!(status.min(0), update, "{turn} {k:?} {rows:?}");
            if let Some(other) = &mut paged {
                assert_eq!(other.put(Some(&entry), &k, text).min(0), update);
                for query in [p, &k] {
                    assert_eq!(
                        other.source(&entry, &stock.source, query),
                        stock.source_at(query)
                    );
                }
                let actual = overlays(app, &stock.source, other);
                let want = stock.source_overlays();
                assert_eq!(actual.len(), want.len());
                for ((p, s), (q, t)) in actual.iter().zip(&want) {
                    assert_eq!(
                        (p.as_os_str(), s),
                        (q.as_os_str(), t),
                        "page {turn} {rows:?}"
                    );
                }
            }
            for query in [p, &k] {
                assert_eq!(
                    map.source(&entry, &stock.source, query),
                    stock.source_at(query),
                    "{turn} {query:?} {rows:?}"
                );
            }
            count += 1;
        }
        assert_eq!(
            overlays(app, &stock.source, &before),
            expected,
            "snapshot {turn}"
        );
        assert_eq!(
            overlays(app, &stock.source, &map),
            stock.source_overlays(),
            "{turn} {rows:?}"
        );
    }
    println!("{count}");
}

// A fault returns the exact Rust answer for one operation. The checks
// must still reject it because no call crossed the generated boundary.
fn presence(fault: &str) {
    use std::sync::atomic::Ordering::Relaxed;
    let hits = &design_imports::SEEN;
    let mut map = Imports::default();
    let key = Path::new("a");
    let n = if fault == "put" {
        2
    } else {
        map.put(None, key, "x")
    };
    assert_eq!(n, 2);
    assert_eq!(hits.swap(0, Relaxed), 4, "bypass put");
    let value = if fault == "find" {
        Some("x")
    } else {
        map.source(Path::new("main"), "", key)
    };
    assert_eq!(value, Some("x"));
    assert_eq!(hits.swap(0, Relaxed), 10, "bypass find");
    let row = if fault == "row" {
        (key, "x")
    } else {
        map.item(0)
    };
    assert_eq!(row, (key, "x"));
    assert_eq!(hits.swap(0, Relaxed), 8, "bypass row");
    let n = if fault == "count" {
        1
    } else {
        map.iter().count()
    };
    assert_eq!(n, 1);
    assert_eq!(hits.swap(0, Relaxed), 9, "bypass count");
}

fn bench(mode: usize) -> u128 {
    let pairs: Vec<_> = (0..32)
        .rev()
        .map(|n| (PathBuf::from(format!("dir/{n}.contract")), "x".repeat(200)))
        .collect();
    let app = Path::new("");
    let start = Instant::now();
    for _ in 0..300 {
        if mode == 1 {
            let m: Imports = black_box(pairs.clone()).into_iter().collect();
            for (key, _) in &pairs {
                black_box(m.source(&app.join("app.contract"), "", key));
            }
            black_box(overlays(Path::new(""), "", &m));
        } else {
            let m = Reference {
                app: PathBuf::new(),
                source: String::new(),
                imported: black_box(pairs.clone()).into_iter().collect(),
            };
            for (key, _) in &pairs {
                black_box(m.source_at(key));
            }
            black_box(m.source_overlays());
        }
    }
    start.elapsed().as_nanos()
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("sweep") => differential(),
        Some("timing") => {
            for i in 0..13 {
                let mut row = [0; 3];
                for k in 0..3 {
                    let j = if i % 2 == 0 { k } else { 2 - k };
                    row[j] = bench(j);
                }
                println!("{row:?}");
            }
        }
        Some("peak") => {
            black_box(bench(args[2].parse().unwrap()));
        }
        Some(fault) => presence(fault),
        _ => panic!(),
    }
}
