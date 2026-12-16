use exact_js_ts_build::{BuildError, Location};


fn main() {
    println!("from \"cli.lsrk\" import ts_request, ts_response");
    let base = r#"{"app_dir":"é","contract_dts":"\n","sources":["x","\uD83D\uDCA1",""],"dev":false,"skip_typecheck":false}"#;
    let cases = [
        base.to_owned(),
        base.replace("\"dev\":false", "\"dev\":true"),
        base.replace("false", "true"),
        base.replace("check\":false", "check\":true"),
        base.replace("\"é\"", "null"),
        base.replace("\"dev\":false", "\"dev\":1"),
        base.replace("\"dev\":false", "\"dev\":true,\"dev\":false"),
        base.replace("\"app_dir\"", "\"app_di\\u0072\""),
        base.replace("\"é\"", "\"a\",\"dep_root\":\"abc\",\"other\":[{},null]"),
        base.replace("\"é\"", "\"a\",\"dep_root\":null"),
        base.replace("\"x\"", "99"),
        base.replace("sources", "absent"),
        format!("{base} x"),
        "[]".into(),
        r#"[".","",[],null,true,true]"#.into(),
        r#"["a","b",["x"],"foo",true,false]"#.into(),
        r#"{"invalid":}"#.into(),
        r#"{}"#.into(),
    ];
    for (i, text) in cases.iter().enumerate() {
        let result = serde_json::from_reader::<_, Request>(text.as_bytes());
        let mode = match &result {
            Err(_) => -2,
            Ok(req) if req.skip_typecheck && !req.dev => -3,
            Ok(req) => req.dev as i32 + req.skip_typecheck as i32,
        };
        println!("fn test_request{i}()->bool:\n  facets no_gc, fuel\n  let s={}\n  var scratch:FixedArray[u8,512]=fixed_new()\n  var data:FixedArray[u8,512]=fixed_new()\n  var parts:FixedArray[u32,32]=fixed_new()",literal(text.as_bytes()));
        println!("  if ts_request(s:,edit scratch:scratch.as_mut_slice(),edit data:data.as_mut_slice(),edit parts:parts.as_mut_slice())!= {mode}: return false");
        if let Ok(req) = result {
            let fields = [
                req.app_dir.to_str().unwrap(),
                req.contract_dts.as_str(),
                req.dep_root.as_ref().map_or("", |s| s.to_str().unwrap()),
            ];
            println!(
                "  if parts[6]!={} or parts[7]!={}: return false",
                req.dep_root.is_some() as u32,
                req.sources.len()
            );
            for (j, value) in fields
                .iter()
                .copied()
                .chain(req.sources.iter().map(String::as_str))
                .enumerate()
            {
                let p = if j >= 3 { 2 * j + 2 } else { 2 * j };
                println!("  if parts[{}]-parts[{p}]!={} or not data.as_slice().eq_at(parts[{p}],{}): return false",p+1,value.len(),literal(value.as_bytes()));
            }
        }
        println!("  return true");
    }
    for i in 0..6 {
        let located = i >= 4;
        let file = "é\n.ts";
        let a = if i < 2 { "code\"" } else { "contract-ts-io" };
        let b = "one\0\ntwo\\";
        let ibc = (0..(i * 51)).map(|x| x as u8).collect::<Vec<_>>();
        let line = if i == 4 { 0 } else { u32::MAX };
        let value: Result<[String; 3], BuildError> = if i < 2 {
            Ok([a.into(), b.into(), encode_hex(&ibc)])
        } else {
            Err(BuildError {
                code: a,
                message: b.into(),
                location: located.then(|| Location {
                    file: file.into(),
                    line,
                    col: 42,
                }),
            })
        };
        let out = serde_json::to_vec(&value).unwrap();
        println!("fn test_response{i}()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,{}]=fixed_new()",out.len());
        let args = format!(
            "ok:{},a:{},b:{},ibc:{},located:{located},file:{},line:{line},col:42",
            i < 2,
            literal(a.as_bytes()),
            literal(b.as_bytes()),
            literal(&ibc),
            literal(file.as_bytes())
        );
        println!(
            "  if ts_response({args},edit dst:dst.as_mut_slice().take_mut({}))!= -1: return false",
            out.len() - 1
        );
        println!(
            "  if ts_response({args},edit dst:dst.as_mut_slice())!={}: return false",
            out.len()
        );
        println!("  return dst.as_slice().eq_at(0,{})", literal(&out));
    }
}
