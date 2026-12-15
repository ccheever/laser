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
fn main() {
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
    let full = || {
        if !module {
            black_box(&p).redecode().unwrap();
        }
        assert_eq!(render(&project::project(&p, &[], None)), expected);
    };
    stock();
    section();
    full();
    println!("pair,rust_ns,k_integrated_ns,rust_repeat_ns,k_section_ns,input_bytes,output_bytes");
    for i in 0..15 {
        let (r, k) = if i % 2 == 0 {
            (elapsed(stock), elapsed(full))
        } else {
            let k = elapsed(full);
            (elapsed(stock), k)
        };
        println!(
            "{i},{r},{k},{},{},{},{}",
            elapsed(stock),
            elapsed(section),
            rows.len(),
            expected.len() + 1
        );
    }
}
