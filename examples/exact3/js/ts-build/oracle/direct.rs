use exact_js_ts_build::admit_bundle_with_origins;
fn main() {
    println!("from \"sourcemap.lsrk\" import ts_map");
    let ok = r#"{"version":3,"sources":["app.ts"],"mappings":"AAAA"}"#;
    let mut cases = vec![
        ok.to_string(),
        r#"{"sources":[],"version":3,"mappings":""}"#.into(),
        r#"{"version":3,"sources":["app.ts"],"names":["x"],"mappings":"AAIAA"}"#.into(),
        r#"{"\u0076ersion":3,"sources":["app\u002ets"],"extra":[0,null],"mappings":"AAIA"}"#.into(),
        r#"[3,["app.ts"],[],"AAAA"]"#.into(),
        r#"[3,["app.ts"],[],"AAAA",0]"#.into(),
        r#"{"version":3,"version":3,"sources":[],"mappings":""}"#.into(),
        r#"{"version":3,"sources":[],"mappings":"AAAA"}"#.into(),
        r#"{"version":3,"sources":["app.ts"],"mappings":"AAAAA"}"#.into(),
        r#"{"version":3,"sources":[1],"mappings":""}"#.into(),
        r#"{"version":3,"sources":["a"],"mappings":""}"#.into(),
        r#"{"version":3,"sources":[],"names":null,"mappings":""}"#.into(),
        r#"{"version":3,"mappings":""}"#.into(),
        r#"{"version":3,"sources":[]}"#.into(),
        "null".into(),
        "{}".into(),
        "{".into(),
        format!("{ok}x"),
    ];
    for v in ["2", "4", "-1", "3.0", "4294967299", "null", "\"3\""] {
        cases.push(ok.replacen('3', v, 1))
    }
    for (i, map) in cases.iter().enumerate() {
        let result =
            admit_bundle_with_origins("window", map, &["app.ts"], Default::default()).unwrap_err();
        let accepted = result.code() == "contract-ts-admission";
        println!("fn test_source{i}()->bool:\n  facets no_gc, fuel\n  var ends:FixedArray[u32,1]=fixed_new()\n  ends[0]=6");
        println!("  var tmp:FixedArray[u8,256]=fixed_new()\n  var mappings:FixedArray[u8,256]=fixed_new()\n  var sources:FixedArray[u32,32]=fixed_new()\n  var files:FixedArray[u32,32]=fixed_new()\n  var rows:FixedArray[u32,5]=fixed_new()");
        println!("  let ok=ts_map(s:{},bundle:b\"window\",paths:b\"app.ts\",ends:ends.as_slice(),edit tmp:tmp.as_mut_slice(),edit mappings:mappings.as_mut_slice(),edit sources:sources.as_mut_slice(),edit files:files.as_mut_slice(),edit rows:rows.as_mut_slice())",literal(map.as_bytes()));
        if accepted {
            let (file, line, col) = result.location.map_or((0, 0, 0), |l| (1, l.line, l.col));
            println!("  return ok and rows[0]==6 and rows[1]==0 and rows[2]=={file} and rows[3]=={line} and rows[4]=={col}");
        } else {
            println!("  return not ok");
        }
    }
}
