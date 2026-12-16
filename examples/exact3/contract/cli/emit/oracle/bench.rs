use exact_plan::Plan;
use k as cli_k;
#[path = "adapter/errors.rs"]
mod errors;
include!(env!("EMIT_BENCH_EXTRA"));
use std::{hint::black_box, time::Instant};
#[path = "adapter/view.rs"]
mod view;
mod project {
    use super::k as cli_k;
    include!("adapter/project.rs");
}
mod k {
    include!(env!("EMIT_BINDINGS"));
}
fn elapsed(mut f: impl FnMut()) -> u128 {
    let start = Instant::now();
    for _ in 0..100 {
        f();
    }
    start.elapsed().as_nanos() / 100
}
include!("scale.rs");
use contract::compile_path_source_all as compile_path_output;
include!("snapshot.rs");
include!("owner_bench.rs");
fn main() {
    if std::env::args().nth(1).as_deref() == Some("owner") {
        return owner_cost();
    }
    if std::env::args().nth(1).as_deref() == Some("snapshot") {
        return snapshot_cost();
    }
    if std::env::args().nth(1).as_deref() == Some("scale") {
        return scale();
    }
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/rust_shapes.rs"
    ));
    let src = tests
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#;")
        .next()
        .unwrap();
    let p = contract::compile(src).unwrap();
    let names = Default::default();
    let ts = std::env::args().nth(1).as_deref() == Some("typescript");
    let module = std::env::args().nth(1).as_deref() == Some("module");
    let p = if module {
        let plan = contract::compile(
            r#"type Upload = {
  myKey: string,
  kind: enum<"on", "off">,
  old: option<enum<"a", "b">>,
}
component App
  view
    text "ok"
"#,
        )
        .unwrap();
        let ty = exact_plan::TypesId(
            plan.types
                .iter()
                .position(|t| plan.str(t.name) == "Upload")
                .unwrap() as u32,
        );
        let mut b = exact_plan::builder::PlanBuilder::from_plan(plan);
        let source = b.source("myCall", &[ty], ty);
        b.module(
            source,
            ("example", "@fixture/example"),
            "call",
            true,
            false,
            "never",
            "",
            r#"{"owner":"mine","json":{"options":["myKey"],"answers":true}}"#,
        );
        b.finish().unwrap()
    } else {
        p
    };
    let oracle = |p| {
        if ts {
            contract::typescript(p)
        } else if module {
            contract::module_rust(p)
        } else {
            contract::rust(p, &names)
        }
    };
    let expected = oracle(&p).unwrap();
    let rows = project::project(&p, &[], None);
    let render = |b: &[u8]| {
        let mut dst = vec![0; expected.len() + 1];
        let n = if ts {
            k::cli_typescript(b, &mut vec![0; b.len()], &mut dst)
        } else if module {
            k::cli_module_rust(b, &mut dst)
        } else {
            k::cli_rust(b, &mut dst)
        }
        .unwrap();
        assert_eq!(n, dst.len() as i64);
        assert_eq!(dst[0], 0);
        dst.remove(0);
        String::from_utf8(dst).unwrap()
    };
    let stock = || {
        assert_eq!(oracle(black_box(&p)).unwrap(), expected);
    };
    let section = || {
        assert_eq!(render(black_box(&rows)), expected);
    };
    let stripped = || {
        let p = black_box(&p);
        let text = if ts {
            typescript_section::typescript(p)
        } else if module {
            contract::module_rust(p)
        } else {
            rust_section::rust(p, &names)
        };
        assert_eq!(text.unwrap(), expected);
    };
    let full = || {
        let mode = if ts {
            17
        } else if module {
            16
        } else {
            18
        };
        assert_eq!(emit(black_box(&p), mode, &[], None).unwrap(), expected);
    };
    stock();
    section();
    full();
    stripped();
    println!(
        "pair,rust_ns,k_integrated_ns,rust_repeat_ns,k_section_ns,rust_section_ns,input_bytes,output_bytes"
    );
    for i in 0..15 {
        let (r, k, rs, ks) = if i % 2 == 0 {
            (
                elapsed(stock),
                elapsed(full),
                elapsed(stripped),
                elapsed(section),
            )
        } else {
            let k = elapsed(full);
            let r = elapsed(stock);
            let ks = elapsed(section);
            (r, k, elapsed(stripped), ks)
        };
        println!(
            "{i},{r},{k},{},{ks},{rs},{},{}",
            elapsed(stock),
            rows.len(),
            expected.len() + 1
        );
    }
}
