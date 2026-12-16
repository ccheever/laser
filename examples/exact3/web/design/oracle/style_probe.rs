#![allow(dead_code, unused_imports)]
use std::cell::RefCell;
mod census {
    #[derive(Default)]
    pub struct ShadowEdit {
        pub used: bool,
        pub alternatives: std::collections::BTreeMap<u32, String>,
    }
}
mod output {
    include!("stock_output.rs");
}
include!("shape_methods.rs");
include!("styles_adapter.rs");

fn adapt(s: &Shape) -> Styles {
    adapt_with_limit(s, Styles::default().limit)
}
fn adapt_with_limit(s: &Shape, limit: usize) -> Styles {
    let mut out = Styles {
        limit,
        ..Styles::default()
    };
    out.add(1, b"", &s.environment);
    for (p, css) in s.sheets.iter().rev() {
        out.add(128, p.as_bytes(), css);
    }
    for (i, css) in &s.shadow.alternatives {
        out.add(32, &i.to_be_bytes(), css);
    }
    for p in &s.paired_documents {
        out.add(16, p.as_bytes(), "");
    }
    for (p, css) in &s.mode_css {
        out.add(2, p.as_bytes(), css);
    }
    out
}

fn shape(i: u64) -> Shape {
    let mut s = Shape {
        shadow: Arc::default(),
        mode_css: BTreeMap::new(),
        sheets: BTreeMap::new(),
        scripts: EditScripts::default(),
        paired_documents: Default::default(),
        environment: if i & 1 == 0 { "a" } else { "界" }.into(),
        has_omitted_styles: i & 4 != 0,
    };
    let keys = ["a", "a/.", "a\0x", "💡", ""];
    let css = ["", "body{}", "x\0y", "\n🎨", "!"];
    let key = keys[(i as usize >> 10) % 5];
    let text = css[(i as usize >> 15) % 5];
    let shadow = Arc::get_mut(&mut s.shadow).unwrap();
    shadow.used = i & 8 != 0;
    if i & 2 != 0 {
        s.mode_css.insert(key.into(), text.into());
    }
    if i & 32 != 0 {
        shadow.alternatives.insert((i >> 32) as u32, text.into());
    }
    if i & 16 != 0 {
        s.paired_documents.insert(key.into());
    }
    if i & 64 != 0 {
        s.scripts.route("a", [""; 5], None);
    }
    if i & 128 != 0 {
        s.sheets.insert(key.into(), text.into());
    }
    if i & 256 != 0 {
        s.sheets.insert("z".into(), "css".into());
    }
    if i & 512 != 0 {
        s.paired_documents.insert("z".into());
    }
    s
}

fn differential() {
    let mut seed = 93828571u64;
    let mut count = 0;
    for i in 0..1000000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = shape(seed);
        let b = shape(if i % 2 == 0 {
            seed ^ (1 << (i / 2 % 20))
        } else {
            seed.rotate_left(19)
        });
        let aa = adapt(&a);
        let bb = adapt(&b);
        let same = a.scripts.matches(&b.scripts);
        let r = aa.assess(
            &bb,
            same,
            a.has_omitted_styles != b.has_omitted_styles,
            b.shadow.used,
        );
        let flags = (a.environment != b.environment) as u32
            | (((a.mode_css != b.mode_css) as u32) << 1)
            | (((a.has_omitted_styles != b.has_omitted_styles) as u32) << 2)
            | ((b.shadow.used as u32) << 3)
            | (((a.paired_documents != b.paired_documents) as u32) << 4)
            | (((a.shadow.alternatives != b.shadow.alternatives) as u32) << 5)
            | (((!same) as u32) << 6);
        let action = match a.sheet_change(&b) {
            Ok(None) => 0,
            Ok(Some(text)) => {
                assert_eq!(bb.document(), text, "seed {seed}");
                1
            }
            Err(_) => 2,
        };
        assert_eq!(r, (flags, action), "seed {seed} at {i}");
        let scheme = if i % 3 == 0 {
            "dark"
        } else if i % 3 == 1 {
            ""
        } else {
            "\0💡"
        };
        match (a.pair_color(scheme), aa.pair(scheme)) {
            (Ok(None), Ok(None)) | (Err(_), Err(-10)) => (),
            (Ok(Some(s)), Ok(Some(k))) => {
                let expected = adapt(&s);
                assert_eq!(k.loan(), expected.loan(), "seed {seed}");
                assert_eq!(
                    k.document(),
                    output::document_sheet(s.sheets.values().next().unwrap()),
                    "seed {seed}"
                );
            }
            _ => panic!("pair mismatch for seed {seed} at {i}"),
        }
        if i < 16384 {
            let left = adapt_with_limit(&a, 4 + i % 9);
            let right = adapt_with_limit(&b, 4 + i % 11);
            for (x, y) in [(&left, &bb), (&aa, &right), (&left, &right)] {
                assert_eq!(
                    x.assess(
                        y,
                        same,
                        a.has_omitted_styles != b.has_omitted_styles,
                        b.shadow.used
                    ),
                    (flags, action),
                    "paged {seed} at {i}"
                );
            }
            match (a.pair_color(scheme), left.pair(scheme)) {
                (Ok(None), Ok(None)) | (Err(_), Err(-10)) => (),
                (Ok(Some(s)), Ok(Some(k))) => {
                    assert_eq!(k.rows(), adapt(&s).rows());
                    assert_eq!(
                        k.document(),
                        output::document_sheet(s.sheets.values().next().unwrap())
                    );
                }
                _ => panic!("paged pair mismatch for seed {seed} at {i}"),
            }
        }
        count += 1;
    }
    println!("{count}");
}

fn presence(fault: &str) {
    use std::sync::atomic::Ordering::Relaxed;
    let mut s = Styles::default();
    let hits = &design_styles::SEEN;
    if fault != "add" {
        s.add(128, b"a", "x");
    }
    assert_eq!(hits.swap(0, Relaxed), 1, "bypass add");
    let loan = if fault == "dump" {
        (vec![128, 97, 120], vec![2, 1])
    } else {
        s.loan()
    };
    assert_eq!(loan, (vec![128, 97, 120], vec![2, 1]));
    assert_eq!(hits.swap(0, Relaxed), 40, "bypass dump");
    let v = if fault == "assess" {
        (0, 0)
    } else {
        s.assess(&s, true, false, false)
    };
    assert_eq!(v, (0, 0));
    assert_eq!(hits.swap(0, Relaxed), 42, "bypass assess");
    let css = if fault == "document" {
        output::document_sheet("x")
    } else {
        s.document()
    };
    assert_eq!(css, output::document_sheet("x"));
    assert_eq!(hits.swap(0, Relaxed), 4, "bypass document");
    let pair = if fault == "fork" {
        true
    } else {
        s.pair("dark").unwrap().is_some()
    };
    assert!(pair);
    assert_eq!(hits.swap(0, Relaxed), 56, "bypass fork");
    let n = if fault == "size" { 3 } else { s.loan().0.len() };
    assert_eq!(n, 3);
    assert_eq!(hits.swap(0, Relaxed), 40, "bypass size");
}
use std::hint::black_box;
fn bench(mode: usize) -> u128 {
    let a = shape(128);
    let b = shape(128 + (35 << 10));
    let x = adapt(&a);
    let y = adapt(&b);
    let start = std::time::Instant::now();
    for _ in 0..6000 {
        if mode == 1 {
            let (mask, action) = black_box(&x).assess(black_box(&y), true, false, false);
            assert_eq!((mask, action), (0, 1));
            black_box(y.document());
            black_box(x.pair("dark").unwrap().unwrap());
        } else {
            let t = black_box(&a);
            assert!(t.same_scripts(black_box(&b)));
            assert_eq!(t.has_omitted_styles, b.has_omitted_styles);
            assert_eq!(t.paired_documents, b.paired_documents);
            assert!(!b.shadow.used);
            assert_eq!(t.shadow.alternatives, b.shadow.alternatives);
            black_box(t.sheet_change(&b).unwrap().unwrap());
            black_box(t.pair_color("dark").unwrap().unwrap());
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
