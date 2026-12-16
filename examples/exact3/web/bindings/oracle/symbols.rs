// Compiled only in the Rust probe, inside binding-stops.rs.
pub(super) fn symbol_case(s: &str, file: &str, line: u32, col: u32, out: Option<&mut Vec<serde_json::Value>>) {
    let mut text = vec![0; s.len()];
    let mut dst = [0; 3];
    let n = crate::web_k::web_bindings_symbol(s.as_bytes(), file.as_bytes(), line, col, &mut text, &mut dst).unwrap();
    let expected = match serde_json::from_str::<Symbols>(s) {
        Err(_) => -2,
        Ok(Symbols { definitions, references }) => {
            let callees: BTreeMap<_, _> = references.into_iter().filter(|r| r.kind=="fn").map(|r|(r.site,r.to)).collect();
            let site = Location { file:file.into(), line, col };
            match callees.get(&site).and_then(|i| definitions.get(*i)) {
                None => -3,
                Some(target) => {
                    let path = target.file.to_str().unwrap();
                    let coords = [target.line, target.col];
                    assert_eq!(n,path.len() as i64,"{s}");
                    let start = dst[0] as usize;
                    assert_eq!(&dst[1..],&coords,"{s}");
                    assert_eq!(&text[start..start+path.len()],path.as_bytes(),"{s}");
                    if let Some(out)=out {
                        out.push(serde_json::json!([28,[line,col],s,file,n,path,coords]));
                    }
                    return
                }
            }
        }
    };
    assert_eq!(n,expected,"{s}");
    if let Some(out)=out {
        out.push(serde_json::json!([28,[line,col],s,file,n,"",[0,0]]));
    }
}

pub(super) fn generated_symbol(x: u64, out: Option<&mut Vec<serde_json::Value>>) {
    let a = x as u32;
    let b = (x>>32) as u32;
    let f = if x&1==0 {"one"} else {"å/two"};
    let kind = if x&2==0 {"fn"} else {"slot"};
    let to = (x>>2)&1;
    let col = b ^ ((a>>3)&1);
    let s=format!(r#"{{"references":[{{"to":{to},"line":{a},"kind":"{kind}","col":{b},"file":"{f}"}}],"definitions":[{{"line":{b},"col":{a},"file":"a"}},{{"file":"b","col":2,"line":1}}]}}"#);
    symbol_case(&s,f,a,col,out)
}

pub(super) fn symbol_cases(out: &mut Vec<serde_json::Value>) {
    for x in 0..16 { generated_symbol(x | (x<<32),Some(out)) }
    let d=r#"[{"file":"d\u00e9f","line":4294967295,"col":0,"meta":{"a":[true,null]}}]"#;
    let r=r#"{"file":"s","kind":"fn","to":0,"line":1,"col":2}"#;
    for item in [r.to_string(),r.replace("fn","var"),r.replace("fn","f\\u006e"),r.replace("file","f\\u0069le"),
        r.replace(":0",":4294967296"),r.replace(":1",":-1"),r.replace(":1",":1.0"),r.replace(":1",":4294967296"),
        r.replace(":2",":2,\"col\":2"),r.replace(",\"col\":2",""),r.replace(":0",":1"),r.replace(":2",":\"2\""),
        r.replace("\"fn\"","1"),r.replace("s\"","z\""),r.replace(":1",":0"),r.replace(":2",":3"),
        format!("{r},{}",r.replace(":0",":1")),format!("{},{}",r.replace(":0",":1"),r)] {
        symbol_case(&format!(r#"{{"extra":[[]],"definitions":{d},"references":[{item}]}}"#),"s",1,2,Some(out))
    }
    for s in ["", "null","{}","[[],[]]","[[],[],[]]",r#"{"references":[]}"#,r#"{"definitions":[],"definitions":[],"references":[]}"#,
        r#"{"definitions":[],"references":[]}x"#,r#"{"definitions":[{}],"references":[]}"#, r#"{"definitions":1,"references":[]}"#,
        r#"{"definitions":[],"references":[1]}"#,r#"{"definitions": [false],"references":[]}"#] {
        symbol_case(s,"s",1,2,Some(out))
    }
    symbol_case(&format!(r#"[[["x",1,2]],[{r}]]"#),"s",1,2,Some(out));
}
