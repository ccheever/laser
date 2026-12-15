use exact_game_core::{assemble_autosave, AutosaveError};
use exact_game_durable::FaultStore;
#[cfg(bench_k)]
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("GC_ABI"));
}

fn main() {
    let source = include_str!(concat!(
        env!("RUST_TREE"),
        "/game/core/tests/autosave_019.rs"
    ));
    let mut cases: Vec<String> = source
        .split("AutosaveTracker::new(\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap().to_string())
        .collect();
    for n in [0, 1, 31, 32, 33, 64] {
        cases.push("x".repeat(n));
    }
    for b in 0..=127u8 {
        cases.push(format!("a{}-", b as char));
    }
    cases.push("ä".into());
    let mut seed = 19u32;
    for n in 0..36 {
        cases.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (32 + seed % 95) as u8 as char
                })
                .collect(),
        );
    }
    let store = FaultStore::default();
    let reference = |s: &str| match assemble_autosave(&store, s).unwrap_err() {
        AutosaveError::InvalidPrefix => 5u32,
        AutosaveError::NoCommittedRoot => 4,
        e => panic!("{e:?}"),
    };
    #[cfg(not(bench_k))]
    {
        println!("pub fn test_gc_archives_prefixes() -> bool:");
        println!("\tlet empty=gc_archives_select(valid: 0, a: 0, b: 0)");
        for s in &cases {
            let bytes = s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>();
            let expected = reference(s);
            if expected == 4 {
                println!("\tif gc_archives_prefix(b\"{bytes}\")!=0 or empty!=4: return false");
            } else {
                println!("\tif gc_archives_prefix(b\"{bytes}\")!={expected}: return false");
            }
        }
        println!("\treturn true");
    }
    #[cfg(bench_k)]
    {
        let run = |k: bool| {
            let start = std::time::Instant::now();
            let mut sum = 0;
            for _ in 0..1000 {
                for s in &cases {
                    let v = std::hint::black_box(s);
                    sum += if k {
                        let x = gc::gc_archives_prefix(v.as_bytes()).unwrap();
                        if x == 0 {
                            gc::gc_archives_select(0, 0, 0).unwrap()
                        } else {
                            x
                        }
                    } else {
                        reference(v)
                    };
                }
            }
            (sum, start.elapsed().as_nanos())
        };
        println!("calls,rust_ns,k_ns");
        for i in 0..9 {
            let a = run(i % 2 == 1);
            let b = run(i % 2 == 0);
            let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
            assert_eq!(r.0, k.0);
            println!("{},{},{}", 1000 * cases.len(), r.1, k.1);
        }
    }
}
