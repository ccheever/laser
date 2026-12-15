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
}
