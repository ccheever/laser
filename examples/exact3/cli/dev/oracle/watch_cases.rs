use std::{fs, path::Path};
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
mod original {
    include!("orig_watch.rs");
    include!("watch_tests.rs");
}
mod port {
    include!("ad_watch.rs");
    include!("watch_tests.rs");
}

fn change(p: &Path, n: usize) {
    if n == 0 {
        if p.is_file() {
            fs::remove_file(p).unwrap();
        }
    } else if fs::metadata(p).map(|m| m.len()).ok() != Some(n as u64) {
        fs::write(p, vec![b'x'; n]).unwrap();
    }
}

macro_rules! generate {
    ($m:ident,$name:ident,$timing:ident) => {
        fn $name(steps: &[[u8; 6]]) -> Vec<usize> {
            use $m::{InputWatch, SourceTarget::*};
            let temp = tempfile::tempdir().unwrap();
            let app = temp.path().canonicalize().unwrap();
            for dir in ["target", "node_modules", ".parts", ".shells", "src"] {
                fs::create_dir(app.join(dir)).unwrap();
            }
            let hidden = app.join(".parts/file");
            let surface = app.join(contract::SURFACE_ARGUMENTS_FILE);
            let strings = app.join("strings");
            let src = app.join("src/app");
            let mut watch = InputWatch::new(&app);
            let mut results = vec![];
            for &[verb, visible, missing, extra, locale, manual] in steps {
                change(&src, visible as usize);
                change(&hidden, missing as usize);
                change(&surface, extra as usize);
                if locale != 0 {
                    fs::create_dir_all(&strings).unwrap();
                } else if strings.is_dir() {
                    fs::remove_dir(&strings).unwrap();
                }
                for dir in ["target", "node_modules", ".parts"] {
                    change(&app.join(dir).join("ignored"), results.len() + 1);
                }
                #[cfg(all(unix, not(target_os = "macos")))]
                {
                    use std::os::unix::ffi::OsStrExt;
                    change(
                        &app.join(std::ffi::OsStr::from_bytes(b"\xff")),
                        results.len() + 1,
                    );
                }
                let target = if verb == 2 || verb == 4 || verb == 7 {
                    Macos
                } else {
                    Web
                };
                if verb > 0 && verb < 8 {
                    let mut paths = vec![surface.clone(), "relative".into()];
                    if matches!(verb, 1 | 2 | 6 | 7) {
                        paths.push(hidden.clone());
                        paths.push(app.join(".parts//./file"));
                    }
                    watch.observe(target, paths, matches!(verb, 3 | 4 | 6 | 7));
                }
                let mut count = 0;
                watch.rebuild(manual != 0, |w| {
                    count += 1;
                    assert!(count <= 4, "watch did not settle");
                    if count == 1 {
                        if verb == 8 {
                            w.observe(Web, vec![hidden.clone()], true);
                        }
                        if verb == 9 {
                            w.observe(Web, vec![], true);
                        }
                        if verb == 10 {
                            change(&src, visible as usize + 1);
                        }
                        if verb == 11 {
                            w.observe(Web, vec![src.clone()], true);
                        }
                    }
                });
                results.push(count);
            }
            results
        }
        fn $timing() {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path();
            for i in 0..64 {
                fs::write(root.join(format!("p{i}")), b"sample").unwrap();
            }
            let mut w = $m::InputWatch::new(root);
            let start = std::time::Instant::now();
            let mut built = 0;
            for i in 0..150 {
                w.rebuild(i % 10 == 0, |_| built += 1);
            }
            println!("{} {}", start.elapsed().as_nanos(), built);
        }
    };
}
generate!(original, stock, time_stock);
generate!(port, adapter, time_adapter);

macro_rules! spelling {
    ($m:ident) => {{
        use $m::{InputWatch, SourceTarget::*};
        let temp = tempfile::tempdir().unwrap();
        let app = temp.path().canonicalize().unwrap();
        let name = app.join(".input");
        let slash = app.join(".input/");
        let dot = app.join(".input/.");
        change(&name, 1);
        let mut w = InputWatch::new(&app);
        let mut trace = Vec::new();
        // A regular file is absent through a trailing directory component.
        for (i, (platform, paths, complete)) in [
            (Macos, vec![slash.clone()], true),
            (Macos, vec![name.clone()], false),
            (Web, vec![name.clone()], true),
            (Web, vec![dot.clone(), name.clone()], true),
            (Macos, vec![], true),
            (Web, vec![name.clone(), dot.clone()], true),
            (Macos, vec![slash.clone()], true),
            (Web, vec![], true),
            (Macos, vec![], true),
        ]
        .into_iter()
        .enumerate()
        {
            w.observe(platform, paths, complete);
            change(&name, 2 + i);
            let mut count = 0;
            w.rebuild(false, |_| {
                count += 1;
                assert!(count <= 2)
            });
            trace.push(count);
        }
        trace
    }};
}

fn main() {
    if let Some(arm) = std::env::args().nth(1) {
        if arm == "k" {
            time_adapter()
        } else {
            time_stock()
        }
        return;
    }
    assert_eq!(spelling!(original), spelling!(port));
    original::embedded();
    port::embedded();
    let mut seed = 6781u32;
    let mut pick = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 16) % n) as u8
    };
    for i in 0..18 {
        let steps = match i {
            0 => vec![
                [0, 0, 0, 0, 0, 0],
                [0, 2, 0, 0, 0, 0],
                [0, 2, 0, 0, 0, 0],
                [11, 2, 0, 0, 0, 1],
                [10, 2, 0, 0, 0, 1],
                [0, 0, 0, 0, 0, 0],
            ],
            1 => vec![
                [8, 0, 0, 0, 0, 1],
                [0, 0, 0, 0, 0, 0],
                [0, 0, 1, 0, 0, 0],
                [2, 0, 1, 0, 0, 0],
                [3, 0, 1, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
                [4, 0, 1, 0, 0, 0],
            ],
            2 => vec![
                [0, 0, 0, 1, 0, 0],
                [0, 0, 0, 1, 0, 0],
                [0, 0, 0, 1, 1, 0],
                [0, 0, 0, 1, 0, 0],
                [0, 0, 0, 0, 0, 0],
            ],
            3 => vec![
                [6, 0, 0, 0, 0, 0],
                [6, 0, 0, 0, 0, 0],
                [5, 0, 1, 0, 0, 0],
                [9, 0, 1, 0, 0, 1],
                [0, 0, 2, 0, 0, 0],
            ],
            _ => (0..16)
                .map(|_| [pick(10), pick(3), pick(3), pick(2), pick(2), pick(2)])
                .collect(),
        };
        let orig = stock(&steps);
        assert_eq!(adapter(&steps), orig, "steps {steps:?}");
        println!("{}", serde_json::to_string(&(steps, orig)).unwrap());
    }
}
