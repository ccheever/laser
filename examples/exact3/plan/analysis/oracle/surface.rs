use super::*;
use a::surface_record::*;
use exact_plan::*;
fn result(x: Result<Value, String>) -> Vec<u8> {
    match x {
        Ok(v) => [vec![0], v.to_bytes()].concat(),
        Err(e) => [vec![1], e.into_bytes()].concat(),
    }
}
pub fn harvest() {
    let mut f = Cases::new("surface");
    let mut p = values::sample();
    for n in [16777215u32,16777216,16777217] {
        let padded = format!("{{}}{}", " ".repeat(n as usize-2));
        let result=decode(&p,TypesId(6),Some(&padded));
        if let Err(message)=&result {assert_eq!(message,&oversize(n as usize));}
        f.case(4,n.to_le_bytes(),[result.is_err() as u8]);
    }
    let mut cases = vec![
        "",
        r#"{"quality":"\ud800\udc00\udbff\udfff\u0800 \u007f\u0080"}"#,
        r#"{"quality":"\ud800"#,
        r#"{"quality":"\ud800\"#,
        r#"{"quality":"\u+042"}"#,
        r#"{"quality":"\uFFFF\uDBFF\uDFFF"}"#,
        r#"{"quality":"\u0000\u00ff\u07ff\u0800\uabcd"}"#,
        r#"{"\q":9}"#,
        r#"{"fps":9}"#,
        r#"{"fps":01}"#,
        "[]",
        "null",
        "1",
        "false",
        "falsX",
        r#"{"e":0,"d":0,"c":0,"b":0,"a":0,"e":1}"#,
        r#"{"c":1,"a":0,"b":0,"e":0,"d":0,"quality":"yes"}"#,
        "true",
        "{}",
        "{",
        "{,",
        "{1}",
        "{}!",
        "{\"x\"}",
        r#"{"x":1,"\u0078":2}"#,
        r#"{"fps":1.25e+2,"idle":true,"items":[1,-2,3.5],"quality":"🦔\n","presented":true}"#,
        r#"{"x":false "z":2}"#,
        r#"{"x":"\uD801\uDC00","quality":"\uD801\uDC00"}"#,
        r#"{"quality":"\uD800"}"#,
        r#"{"quality":"\uDFFF"}"#,
        r#"{"quality":"\ud800\u0123"}"#,
        r#"{"quality":"\uadg0"}"#,
        r#"{"quality":"\s"}"#,
        "{\"q\":\"\n\"}",
        "{\"x",
        "{\"z\\",
        r#"{"idle":1}"#,
        r#"{"idle":null}"#,
        r#"{"items":[1,null]}"#,
        r#"{"fps":false}"#,
        r#"{"fps":null}"#,
        r#"{"x":1.}"#,
        r#"{"x":-}"#,
        r#"{"x":1e}"#,
        r#"{"x":1e999}"#,
        r#"{"x":tru}"#,
        r#"{"x":[1,]}"#,
        r#"{"unknown":{"x":2}}"#,
    ];
    let deep = "[".repeat(33);
    cases.push(&deep);
    let at_limit = format!("{}0{}", "[".repeat(32), "]".repeat(32));
    cases.push(&at_limit);
    let nested = format!("{}{{}}{}", "[".repeat(32), "]".repeat(32));
    cases.push(&nested);
    // Sorted insertion visits eight links at key 256 and nine at 257.
    let wide = [255, 256, 257].map(|n| {
        let keys = (0..n).map(|i| format!(r#""k{i:03}":0"#)).collect::<Vec<_>>();
        format!("{{{}}}", keys.join(","))
    });
    cases.extend(wide.iter().map(String::as_str));
    for text in cases {
        for op in [1, 2] {
            let mut s = wire::pack(&p, 6);
            s.extend(text.as_bytes());
            let v = if op == 1 {
                decode(&p, TypesId(6), Some(text))
            } else {
                decode_published(&p, TypesId(6), text)
            };
            f.case(op, s, result(v));
        }
    }
    for i in [0, 6] {
        f.case(0, wire::pack(&p, i), result(decode(&p, TypesId(i), None)))
    }
    for v in [None, Some("{}"), Some("[]"), Some(r#"{"presented":true}"#)] {
        let mut b = wire::pack(&p, 0);
        let mut m = std::collections::BTreeMap::new();
        if let Some(t) = v {
            m.insert("surface".into(), t.into());
            put(&mut b, "surface");
            put(&mut b, t)
        }
        let d = match answer(&p, &m, 0) {
            Ok(v) => result(Ok(v)),
            Err(exact_data_seam::DataError::Unavailable(e)) => result(Err(e)),
            Err(e) => panic!("{e:?}"),
        };
        f.case(3, b, d)
    }
    p.resources[0].args.len = 0;
    let Err(exact_data_seam::DataError::BadArguments(e)) = answer(&p, &Default::default(), 0)
    else {
        panic!()
    };
    f.case(3, wire::pack(&p, 0), [vec![2], e.into_bytes()].concat());
    p.list_maxima = vec![ListMaximaRow { maximum: 0 }; 7];
    p.list_maxima[5].maximum = 1;
    let t = r#"{"items":[0,1]}"#;
    let mut b = wire::pack(&p, 6);
    b.extend(t.as_bytes());
    f.case(1, b, result(decode(&p, TypesId(6), Some(t))));
    for i in random().take(6) {
        let t = format!(r#"{{"fps":{i}.12345}}"#);
        let mut b = wire::pack(&p, 6);
        b.extend(t.as_bytes());
        f.case(1, b, result(decode(&p, TypesId(6), Some(&t))));
    }
    for t in [r#"{"items":[]}"#, r#"{"items":[0]}"#] {
        let mut b = wire::pack(&p, 6);
        b.extend(t.as_bytes());
        f.case(1, b, result(decode(&p, TypesId(6), Some(t))));
    }
    p.fields[0].ty = TypesId(6);
    f.case(0, wire::pack(&p, 6), result(decode(&p, TypesId(6), None)));
}
