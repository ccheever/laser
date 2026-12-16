use super::*;
pub fn extra(i: u32, ty: &str, name: &str, other: &str) {
    let span = Span::at(1, 2, 3, i);
    let options = json!({(name):ty,"f":{"type":"path","list":true},"t":"option<Foo[]>"});
    let map = options.as_object().unwrap();
    let entry = json!({"options":options});
    let interface = json!({"shapes":{"Foo":{"first":"Foo","method":"option<shape-name[]>","nested":{"type":"Bar"}},"Bar":{"again":"Foo","z":ty}}});
    assert_eq!(
        generated_shapes::fields(map, span),
        declaration::ref_fields(map, span),
        "fields {i} {options}"
    );
    assert_eq!(
        generated_shapes::type_expr(ty, span),
        declaration::ref_ty(ty, span),
        "ty {i} {ty:?}"
    );
    assert_eq!(
        generated_shapes::bare(ty),
        declaration::ref_bare(ty),
        "bare {i} {ty:?}"
    );
    assert_eq!(
        generated_shapes::shape_names(&entry, &interface),
        declaration::ref_names(&entry, &interface),
        "names {i} {entry}"
    );
    let spec = if i % 2 == 0 {
        json!("Foo[]")
    } else {
        json!({"type":ty})
    };
    assert_eq!(
        generated_shapes::carries(&spec, &interface),
        declaration::ref_bytes(&spec, &interface),
        "carries {i} {spec}"
    );
    let input = [other, name, ty, name, "", other];
    let expected = input.into_iter().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        generated_shapes::ordered(input.into_iter()),
        expected.into_iter().collect::<Vec<_>>(),
        "tag set {i}"
    );
}

fn encode_type(mut ty: &contract_syntax::TypeExpr) -> Vec<u8> {
    use contract_syntax::TypeExpr;
    let mut out = Vec::new();
    loop {
        match ty {
            TypeExpr::Named(s, _) => {
                out.push(2);
                out.extend(s.as_bytes());
                return out;
            }
            TypeExpr::Option(inner, _) => {
                out.push(3);
                ty = inner;
            }
            TypeExpr::List(inner, _) => {
                out.push(4);
                ty = inner;
            }
            _ => panic!("expected a named leaf"),
        }
    }
}
pub fn cases() {
    let span = Span::default();
    for spec in [
        json!("string"),
        json!({"type":"path","list":true}),
        json!({"type":"path","optional":true}),
        json!({"type":"path"}),
        json!({"type":"number"}),
        json!({"type":false}),
        json!(true),
        json!("invalid"),
    ] {
        let obj = json!({"x":spec});
        let (status, value) = match declaration::ref_fields(obj.as_object().unwrap(), span) {
            Ok(v) => (0, json!(encode_type(&v[0].ty))),
            Err(e) => (1, json!(e)),
        };
        println!("{}", json!([10, obj, "", status, value, 0]));
    }
    for text in [
        "",
        " []",
        "Q",
        "option<>",
        " option< bool[] > ",
        "option<option<number[]>[]>",
        "option<json<X>>",
        "handle<T>",
        "bytes",
        "x",
        "JSON",
        "a[]",
        " option<X>[][] ",
        "option< Z >",
        "option<Q[]",
        "option<  >[]",
        "option<string>",
        "json<bytes>",
        "enum<a|>",
        "[]",
        "[]x",
        "💭",
    ] {
        let (status, value) = match declaration::ref_ty(text, span) {
            Ok(v) => (0, json!(encode_type(&v))),
            Err(e) => (1, json!(e)),
        };
        println!("{}", json!([11, text, "", status, value, 0]));
        let (name, many) = declaration::ref_bare(text);
        println!("{}", json!([14, text, "", 0, name, u32::from(many)]));
    }
    for shape in [
        json!(null),
        json!({}),
        json!({"X":{"a":"shape-name","n":false,"b":"option<shape-name>"}}),
        json!({"X":{"a":"X","b":"Y"},"Y":{"t":{"type":"bytes"}}}),
        json!({"X":{"a":"X","b":"Y"},"Y":{"q":"X"}}),
        json!({"X":{"a":"option<bytes[]>","b":"string|bytes"}}),
    ] {
        let interface = json!({"shapes":shape});
        let entry = json!({"options":{"a":"shape-name","b":"X","c":"option<X[]>","d":false}});
        let names = declaration::ref_names(&entry, &interface);
        println!(
            "{}",
            json!([12, [entry["options"], shape], "", 0, names, 0])
        );
        for spec in [
            json!("X"),
            json!({"type":"option<X[]>"}),
            json!("bytes"),
            json!("string|bytes"),
            json!(null),
        ] {
            let yes = declaration::ref_bytes(&spec, &interface);
            println!("{}", json!([13, [spec, shape], "", 0, "", u32::from(yes)]));
        }
    }
}
pub fn schema(doc: &Value, digest: &str) -> Result<String, String> {
    let mut rows = Vec::new();
    let (pkg, local) = generated_shapes::schema(doc, digest, |entry, pkg, extension, request| {
        let _ = declaration::schema_entry(entry, pkg, doc, Span::default())?;
        rows.push(json!([entry, extension, request]));
        Ok(())
    })?;
    assert_eq!(pkg, doc["name"].as_str().unwrap());
    assert_eq!(local, pkg.starts_with("local/"));
    Ok(Value::Array(rows).to_string())
}
