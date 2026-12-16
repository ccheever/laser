/// This function is appended only to a disposable shipping scan module.
/// The two arms share inputs, the release profile and the allocator.
pub fn bench_fonts() {
    use super::rows::{Declared, Fonts};
    use std::{hint::black_box, sync::Arc, time::Instant};
    let file = File::default();
    let attrs: Vec<_> = ["color", "font-family", "font-weight", "font-style"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let span = Span::point(i as u32 + 1, 2);
            Attr {
                name: name.into(),
                value: Expr::Str("ink".into(), span),
                span,
                written: true,
            }
        })
        .collect();
    let make = |n| {
        let fonts = ["Atlas", "atlas", "Écho"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| {
                (
                    name.into(),
                    crate::DeclaredFont {
                        stack: exact_plan::StacksId(i as u32),
                        faces: vec![(400, false), (700, true)],
                    },
                )
            })
            .collect();
        Arc::new(Declared::new(
            fonts,
            vec![(
                "a/font".into(),
                "/real/file".into(),
                n,
                Some(std::time::UNIX_EPOCH),
            )],
        ))
    };
    let old = make(123);
    let current = [make(123), make(124)];
    let frame = |k: bool| {
        let (file, a, declared) = (black_box(&file), black_box(&attrs), black_box(&old));
        if k {
            design_fonts(file, a, true, declared)
        } else {
            let family = a.iter().any(|r| r.name == "font-family") || has_class_family(file, a);
            let snapshot = Fonts::of(file, a, true, declared);
            let extend = family && snapshot.is_some();
            (snapshot, extend)
        }
    };
    let changed = |k: bool, i: usize| {
        let (a, b) = (black_box(&old), black_box(&current[i]));
        if !k {
            return a != b;
        }
        let (count, names, rows, faces, past, live) = super::rows::design_declarations(a, b);
        let n = rows.len() / 3;
        let bit = crate::ffi::cl_theme_declared_changed(
            count,
            &names,
            &rows,
            &faces,
            &past,
            &live,
            &mut vec![0; names.len()],
            &mut vec![0; 16 * n],
            &mut vec![0; 12 * n],
        )
        .unwrap();
        assert!(bit <= 1);
        bit == 1
    };
    let mode = std::env::args().nth(1);
    if mode.is_none() {
        assert_eq!(frame(false), frame(true));
        for i in 0..2 {
            assert_eq!(changed(false, i), i == 1);
            assert_eq!(changed(true, i), i == 1);
        }
    }
    for task in ["frame", "declared"] {
        let time = |k| {
            let start = Instant::now();
            if task == "frame" {
                for _ in 0..50_000 {
                    black_box(frame(k));
                }
            } else {
                for i in 0..50_000 {
                    black_box(changed(k, i % 2));
                }
            }
            start.elapsed().as_nanos()
        };
        if let Some(arm) = &mode {
            for _ in 0..5 {
                black_box(time(arm == "K"));
            }
            continue;
        }
        for i in 0..13 {
            let first = time(i % 2 == 1);
            let second = time(i % 2 == 0);
            let (rust, k) = if i % 2 == 0 {
                (first, second)
            } else {
                (second, first)
            };
            println!("{task},{i},{rust},{k},{}", time(false));
        }
    }
}
