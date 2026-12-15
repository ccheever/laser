use super::*;
use exact_js_value::Shape;
use serde_json::json;
pub fn harvest() {
    let mut f = Cases::new("check");
    let mut run = |v, t: &Shape, path: &str| {
        f.case(
            0,
            tool_wire::pack(&v, t, path),
            a::tools::check(&v, t, path).err().unwrap_or_default(),
        )
    };
    let t = Shape::record(vec![
        ("id".into(), Shape::String),
        ("page".into(), Shape::Number),
        ("note".into(), Shape::option(Shape::String)),
    ]);
    for v in [
        json!({"id":"a","page":3,"note":null}),
        json!({"id":"a","note":null}),
        json!({"id":"a","page":3}),
        json!({"id":"a","page":"3","note":null}),
        json!({"id":"a","page":3,"note":null,"x":1}),
        json!({"note":2,"page":3,"id":"x"}),
    ] {
        run(v, &t, "")
    }
    run(json!([true, 1]), &Shape::list(Shape::Bool), "flags");
    run(json!([{"page":42}]), &Shape::list(t), "a");
    for v in [
        json!(false),
        json!({"x":[33.4,-1,"foo\n\"λ",{},true]}),
        json!(null),
        json!([]),
        json!(3.0),
    ] {
        run(v, &Shape::Unit, "")
    }
    for x in random().take(8) {
        run(json!([x]), &Shape::list(Shape::String), "args")
    }
}
