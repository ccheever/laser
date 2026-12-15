#[cfg(generated)]
include!("url_generated.rs");
use serde_json::json;
mod wire;

fn main() {
    // Use the same routed plan as the saved-image tests.
    let notes = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-engine/src/kept_answers_tests.rs"
    ));
    let source = notes
        .split_once("const KEPT_NOTES: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let plan = contract::compile(source).unwrap();
    let words = wire::Wire::plan(&plan).unwrap();
    #[cfg(generated)]
    compare(&plan, &words.0);
    println!("{}", json!(words.0));
    for url in [
        "/",
        "/item/42",
        "/item/%34%32",
        "/item/é",
        "/item/%E2%9C%93",
        "/item/a%2Fb",
        "/item/a+b",
        "/item/42/",
        "/item/42?q=x",
        "/item/42#frag",
        "/item/%25",
        "",
        "/other",
        "/item",
        "/item/",
        "item/42",
        "//item/42",
        "/item/%",
        "/item/%zz",
        "/item/%ff",
        "/item/a/b",
        "/item/a/../b",
        "/item/\0",
        "/item/42?x=1&x=2",
    ] {
        let result = exact_core_route::canonical_url(&plan, Some(url));
        let answer = match result {
            Ok(canonical) => json!([url, null, canonical, ""]),
            Err(error) => json!([url, format!("{:?}", error.reason), error.detail, error.fix]),
        };
        println!("{answer}");
    }
    admission_tables(source);
}

#[cfg(generated)]
extern crate self as ce_bindings;
#[cfg(generated)]
pub use laser::cr_canonical;
#[cfg(generated)]
mod ce_route;

// With no requested URL, admission validates declarations without
// resolving a path. Keep the mutated plan wire alongside each answer.
fn admission_tables(source: &str) {
    for case in 0..8 {
        let mut plan = contract::compile(source).unwrap();
        assert!(plan.routes.len() >= 2);
        match case {
            0 => (),
            1 => plan.router = None,
            2 => plan.routes[1].name = plan.routes[0].name,
            3 => plan.routes[1].pattern = plan.routes[0].pattern,
            4 => plan.routes[1].pattern = plan.routes[1].name,
            5 => plan.routes[0].tab = true,
            6 => {
                plan.routes[0].notfound = true;
                plan.routes[1].notfound = true;
            }
            _ => plan.routes.clear(),
        }
        let stock = exact_core_route::canonical_url(&plan, None);
        #[cfg(generated)]
        assert_eq!(stock, ce_route::canonical_url(&plan, None), "admission case {case}");
        let wire = wire::Wire::plan(&plan).unwrap();
        let row = match stock {
            Ok(text) => json!([null, null, text, "", wire.0]),
            Err(e) => json!([null, format!("{:?}", e.reason), e.detail, e.fix, wire.0]),
        };
        println!("{row}");
    }
}
