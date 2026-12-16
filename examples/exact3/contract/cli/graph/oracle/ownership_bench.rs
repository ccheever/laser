#![allow(dead_code)]
#[path = "abi/bindings.rs"]
mod bindings;
#[path = "abi/ledger.rs"]
mod ledger;
#[path = "abi/media.rs"]
mod media;
#[path = "abi/redact.rs"]
mod redact;
#[path = "abi/tables.rs"]
mod tables;
use std::{collections::HashMap, hint::black_box as opaque, path::Path, time::Instant};

fn pair(label: &str, mut test: impl FnMut(bool)) {
    let mut sample = |k| {
        let start = Instant::now();
        for _ in 0..10000 {
            test(k)
        }
        start.elapsed().as_nanos()
    };
    for i in 0..21 {
        let (r, k) = if i % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let k = sample(true);
            (sample(false), k)
        };
        println!("{label},{i},{r},{k},{}", sample(false));
    }
}
fn main() {
    println!("task,pair,rust_ns,k_ns,repeat_ns");
    let word = |first| media::CliGraphWord {
        first,
        last: first + 1,
    };
    let face = |i| media::CliGraphFace {
        source: word(i),
        italic: 0,
        weight: 400,
    };
    let fonts = [0, 2].map(|first| media::CliGraphFamily {
        name: word(0),
        first,
        count: 2,
    });
    let faces = [face(1), face(2), face(2), face(1)];
    let sounds = [word(1), word(1)];
    let rust_faces = [
        [(400, false, "X"), (400, false, "Y")],
        [(400, false, "Y"), (400, false, "X")],
    ];
    pair("media", |k| {
        let mut keep = [0u8; 4];
        if k {
            assert_eq!(
                media::cli_graph_media(
                    opaque(b"AXY"),
                    opaque(&fonts),
                    opaque(&faces),
                    opaque(&sounds),
                    &mut keep
                )
                .unwrap(),
                0
            );
        } else {
            let [mut a, mut b] = opaque(rust_faces);
            a.sort();
            b.sort();
            keep = [
                1,
                u8::from(opaque("A") != opaque("A") || a != b),
                1,
                u8::from(opaque("X") != opaque("X")),
            ];
        }
        assert_eq!(opaque(keep), [1, 0, 1, 0]);
    });
    let key = bindings::CliGraphWord { first: 0, last: 1 };
    let sub = bindings::CliGraphWord { first: 1, last: 4 };
    pair("bindings", |k| {
        let mut bits = [0, 0];
        let package = opaque("local/a");
        if k {
            assert_eq!(
                bindings::cli_graph_bind(
                    opaque(b"ax.y"),
                    package.as_bytes(),
                    &[key],
                    &[key],
                    &[key],
                    &[key, sub],
                    true,
                    false,
                    true,
                    &mut bits,
                    b"import",
                    0,
                    &mut [],
                )
                .unwrap(),
                0
            );
        } else {
            let modules = opaque(["a", "x.y"]);
            let names = opaque(["a"]);
            let shapes = opaque(["a"]);
            if package.starts_with("local/") {
                assert!(opaque(["a"]).iter().all(|t| shapes.contains(t)));
                assert!(names.iter().all(|s| modules.contains(s)));
            }
            for (m, f) in modules.iter().zip(&mut bits) {
                if !package.starts_with("local/") || !m.contains('.') {
                    *f |= 1
                }
                *f |= 2;
            }
        }
        assert_eq!(opaque(bits), [3, 2]);
    });
    let filenames = ["z.json", "a.json", "a.txt", "x.json", ".json", "y.JSON"];
    let mut bytes = vec![];
    let rows: Vec<_> = filenames
        .iter()
        .map(|s| {
            let first = bytes.len() as u32;
            bytes.extend_from_slice(s.as_bytes());
            tables::CliGraphWord {
                first,
                last: bytes.len() as u32,
            }
        })
        .collect();
    pair("tables", |k| {
        let mut indices = [0; 6];
        let n = if k {
            tables::cli_graph_table_order(opaque(&bytes), opaque(&rows), &mut indices).unwrap()
                as usize
        } else {
            let files = opaque(filenames);
            let mut n = 0;
            for (i, path) in files.iter().enumerate() {
                if Path::new(path).extension().is_some_and(|ext| ext == "json") {
                    indices[n] = i as u32;
                    n += 1
                }
            }
            indices[..n].sort_by_key(|&i| Path::new(files[i as usize]));
            n
        };
        assert_eq!(opaque(&indices[..n]), [1, 3, 0]);
    });
    let mut keys = [0u8; 128];
    let mut slots = [ledger::CliGraphEntry::default(); 4];
    let mut index = ledger::CliGraphIndex::default();
    let mut cache = HashMap::new();
    for path in ["/a.json", "/c.json", "/b.json", "/d.json"] {
        let id =
            ledger::cli_graph_cache_slot(path.as_bytes(), true, &mut index, &mut keys, &mut slots)
                .unwrap();
        cache.insert(Path::new(path), id);
    }
    pair("cache_hit", |k| {
        let path = opaque("/b.json");
        let id = if k {
            ledger::cli_graph_cache_slot(path.as_bytes(), false, &mut index, &mut keys, &mut slots)
                .unwrap()
        } else {
            *cache.get(Path::new(path)).unwrap()
        };
        assert_eq!(opaque(id), 3);
    });
    pair("redact", |k| {
        let input = opaque("error /tmp/root/file at /tmp/root");
        let path = opaque("/tmp/root");
        let public = opaque("pkg");
        let text = if k {
            let mut dst = vec![0; input.len()];
            let n = redact::cli_graph_redact(
                input.as_bytes(),
                path.as_bytes(),
                public.as_bytes(),
                0,
                &mut dst,
            )
            .unwrap();
            dst.truncate(n as usize);
            String::from_utf8(dst).unwrap()
        } else {
            input.replace(path, public)
        };
        assert_eq!(opaque(text), "error pkg/file at pkg");
    });
}
