// Run these same public calls against both libraries, without Rust test hooks.
use exact_js_value::{self as js, Shape, declared, json, slab};
use exact_plan::{TypeKind, Value, builder::PlanBuilder};

fn main() {
    #[cfg(jv_observe)]
    if let Some(n) = std::env::args().nth(1) {
        js::SKIP.store(n.parse().unwrap(), std::sync::atomic::Ordering::Relaxed);
    }
    let mut builder = PlanBuilder::new(0, 0);
    let ty = builder.primitive(TypeKind::Number);
    let source = builder.source("data", &[], ty);
    builder.fetch(source, "GET", "x", "x", &[], &[], "json", "", "/n");
    let p = builder.plan();
    let v = serde_json::json!({"errors":[{"message":"bad"}],"n":4});
    println!(
        "{:?} {:?} {:?}",
        declared::array_index("3"),
        declared::pointer(&v, "/n"),
        declared::graphql_error(&v)
    );
    let answer = declared::project(p, &p.fetches[0], ty, br#"{"n":4}"#)
        .ok()
        .unwrap();
    let shape = Shape::from_plan(p, ty).unwrap();
    println!(
        "{:?} {} {:?}",
        answer.to_bytes(),
        shape == Shape::Number,
        js::from_json_text("2", &shape).unwrap().to_bytes()
    );
    let cache = std::cell::RefCell::new(js::Rows::default());
    let r = js::reply_reusing(r#"{"value":3}"#, &shape, &cache).unwrap();
    println!("{:?} {}", r.value.unwrap().to_bytes(), cache.borrow().len());
    let mut j = json::parse(br#"{"a":[1,"s"]}"#).unwrap();
    j["b"] = json::Json::from(42i64);
    println!(
        "{} {} {} {} {:?} {}",
        j.text(),
        j == j.clone(),
        j["a"][0] == 1,
        j["a"][1] == "s",
        j["b"].as_i64(),
        json::parse(b"[").unwrap_err()
    );
    let l =
        slab::SlabLayout::from_fields(None, vec![("s".into(), slab::ColumnKind::String, false)])
            .unwrap();
    let b = slab::encode_rows(
        &[Value::record(vec![Value::str("a🍂")])],
        &l,
        slab::StringOffsetUnit::Utf16CodeUnits,
    )
    .unwrap();
    let view = slab::SlabView::open(&b, &l).unwrap();
    println!("{b:?} {:?}", view.str_at(0, 0));
    #[cfg(jv_observe)]
    {
        let mut missing = false;
        for (name, n) in js::counts() {
            eprintln!("{name} {n}");
            missing |= n == 0;
        }
        if missing {
            std::process::exit(3);
        }
    }
}
