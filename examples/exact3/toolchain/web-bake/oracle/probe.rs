// Compare facade behavior using the same source against both libraries.
use exact_plan::Value;
use exact_web_bake::{Module, Refusal, Work};
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = Refusal::new("id", "error🌍");
    println!("{:?} {}", e, serde_json::to_string(&e).unwrap());
    let e = e.at("old").at("");
    println!("{:?} {}", e, serde_json::to_string(&e).unwrap());
    let work = Work::default();
    println!("{:?}", work.counts());
    work.built();
    let input = Value::record(vec![Value::str("a"), Value::list(vec![])]).to_bytes();
    let source = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/refusals.rs"));
    let wat = source
        .split_once("const REPLY: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    for body in [
        "i64.const 8589934592",
        "i32.const 1 global.get $calls i32.const 1 i32.gt_u i32.store8 i64.const 8589934592",
    ] {
        let wasm = wat::parse_str(wat.replace("BODY", body)).unwrap();
        let module = Module::compile(&wasm, &work).unwrap();
        // Rust takes last before replay and takes first only after
        // a successful current replay. Exercise finish and retry.
        for retry in [false, true] {
            let mut history = module.batch(&work);
            println!("{:?}", history.evaluate(&input));
            println!("{:?}", history.evaluate(&input));
            if retry {
                println!("{:?}", history.evaluate(&input));
            }
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| history.finish()));
            match result {
                Ok(r) => println!("{r:?}"),
                Err(p) => println!(
                    "panic {:?}",
                    p.downcast_ref::<String>()
                        .map(String::as_str)
                        .or_else(|| p.downcast_ref::<&str>().copied())
                ),
            }
        }
        let mut batch = module.batch(&work);
        println!(
            "{:?} {:?} {:?}",
            batch.evaluate(&input),
            batch.finish(),
            work.counts()
        );
    }
}
