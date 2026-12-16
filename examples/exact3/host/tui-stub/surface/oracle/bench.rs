use exact_plan::{Plan, TypesId};
use std::hint::black_box;
use std::time::Instant;

mod tui_abi {
    include!(env!("TUI_ABI"));
}
mod port {
    use super::*;
    mod transport {
        include!(env!("TRANSPORT"));
    }
    fn wire_session() -> transport::host::Session {
        let mut s = transport::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        s
    }
    include!(env!("SIGNATURE"));
}

fn main() {
    let source = include_str!("../tests/tui_integration.rs");
    let fixture = source
        .split_once("let contract_src = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let path = std::env::temp_dir().join("bench.contract");
    std::fs::write(&path, fixture).unwrap();
    let plan = contract::compile_path_terminal(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let mut keys: Vec<_> = plan.sources.iter().map(|r| plan.str(r.name)).collect();
    assert!(!keys.is_empty());
    keys.extend(["", "unknown", "é"]);
    let query = match std::env::args().nth(1).unwrap().as_str() {
        "rust" | "control" => exact_tui_stub::wire::source_signature,
        "k" => port::source_signature,
        _ => unreachable!(),
    };
    let run = |n: usize| {
        let mut sum = 0u64;
        for i in 0..n {
            if let Some((args, ret)) = query(black_box(&plan), black_box(keys[i % keys.len()])) {
                sum = sum.wrapping_mul(31).wrapping_add(1 + u64::from(ret.0));
                for id in args {
                    sum = sum.wrapping_mul(31).wrapping_add(u64::from(id.0));
                }
            }
        }
        black_box(sum)
    };
    run(5000);
    let at = Instant::now();
    let result = run(200_000);
    println!("{} {}", at.elapsed().as_nanos(), result);
}
