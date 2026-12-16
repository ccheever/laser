use exact_apple_tool::build::seed_patches::*;
use std::{hint::black_box, time::Instant};
type Result<T> = std::result::Result<T, String>;
mod seed_patches;
use seed_patches::native as k;
fn main() {
    let reg = registry();
    let dir = exact_apple_tool::root().join("apple/swift");
    let name = "Head.swift";
    let source = std::fs::read_to_string(dir.join(name)).unwrap();
    let expected = reg
        .apply_to_source(name, &source, SeedSelection::All)
        .unwrap();
    let capacity = source.len().max(expected.len()) + 4096;
    let trial = |mode| {
        let start = Instant::now();
        for _ in 0..40 {
            let value = if mode == 0 {
                let mut data = vec![0; capacity];
                let n = k::ffi::at_apply_to_source(
                    name.as_bytes(),
                    black_box(source.as_bytes()),
                    &[],
                    false,
                    &mut data,
                )
                .unwrap();
                data.truncate(n.try_into().unwrap());
                String::from_utf8(data).unwrap()
            } else if mode == 1 {
                reg.apply_to_source(name, black_box(&source), SeedSelection::All)
                    .unwrap()
            } else {
                apply_to_source(name, black_box(&source), SeedSelection::All).unwrap()
            };
            assert_eq!(black_box(value), expected);
        }
        start.elapsed().as_nanos()
    };
    println!("{} {} {}", source.len(), expected.len(), capacity);
    for i in 0..13 {
        let mut sample = [0; 4];
        for j in 0..4 {
            let index = (j + i) % 4;
            sample[index] = trial([0, 1, 1, 2][index]);
        }
        if i >= 2 {
            println!("{} {} {} {}", sample[0], sample[1], sample[2], sample[3]);
        }
    }

    let output = std::path::Path::new("bench-stage");
    let expected_path = output.join("seeded_swift/Head.swift");
    let paths = [dir.join("Other.swift"), dir.join(name), output.join(name)];
    let run = |use_k| {
        let start = Instant::now();
        for _ in 0..10 {
            let mut inputs = black_box(paths.clone());
            if use_k {
                seed_patches::stage_development_sources(true, &mut inputs, output).unwrap();
            } else {
                stage_development_sources(true, &mut inputs, output).unwrap();
            }
            assert_eq!(inputs[0], paths[0]);
            assert_eq!(inputs[1], expected_path);
            assert_eq!(inputs[2], paths[2]);
            assert_eq!(std::fs::read(&inputs[1]).unwrap(), expected.as_bytes());
        }
        start.elapsed().as_nanos()
    };
    for i in 0..13 {
        let mut sample = [0; 3];
        for j in 0..3 {
            let index = (i + j) % 3;
            sample[index] = run(index == 0);
        }
        if i >= 2 {
            println!("{} {} {}", sample[0], sample[1], sample[2]);
        }
    }

    // Adversarial edited registries from G5. Time full owned application,
    // including the normal K adapter's conversion and both error strings.
    for kib in [256, 1024, 2048] {
        let src = "a".repeat(kib * 1024);
        let find = "a".repeat(kib * 4 - 1) + "b";
        let reg = SeedRegistry {
            schema_version: 1,
            retired_seeds: vec![],
            patches: vec![SeedPatch {
                file: "x".into(),
                seeds: vec![],
                infrastructure: false,
                find: find.clone(),
                replace: "".into(),
            }],
        };
        let port = seed_patches::SeedRegistry {
            schema_version: 1,
            retired_seeds: vec![],
            patches: vec![seed_patches::SeedPatch {
                file: "x".into(),
                seeds: vec![],
                infrastructure: false,
                find,
                replace: "".into(),
            }],
        };
        let expected = reg
            .apply_to_source("x", &src, SeedSelection::All)
            .unwrap_err();
        assert!(expected.ends_with("found 0"));
        for i in 0..13 {
            let mut times = [0; 3];
            for j in 0..3 {
                let arm = (i + j) % 3;
                let start = Instant::now();
                let got = if arm == 0 {
                    port.apply_to_source("x", black_box(&src), seed_patches::SeedSelection::All)
                } else {
                    reg.apply_to_source("x", black_box(&src), SeedSelection::All)
                };
                assert_eq!(black_box(got).unwrap_err(), expected);
                times[arm] = start.elapsed().as_nanos();
            }
            if i >= 2 {
                println!("{} {} {} {}", kib, times[0], times[1], times[2]);
            }
        }
    }
}
