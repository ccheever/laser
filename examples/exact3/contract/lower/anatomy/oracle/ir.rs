// The private fields are observed alongside the unedited SlotChains impl.
// Sorting the map keys makes the wire order independent of the hash seed.
fn ir_cases() {
    fn put(out: &mut Vec<u8>, code: u32, s: &str) {
        out.extend(code.to_le_bytes());
        out.extend((s.len() as u32).to_le_bytes());
        out.extend(s.as_bytes());
    }
    for s in [
        r#"null"#,
        r#"{}"#,
        r#"[]"#,
        r#"true"#,
        r#"["a",4,{},null]"#,
        r#"[{"library":true}]"#,
        r#"[{"library":true,"chain":[null,{},2,"oops"]}]"#,
        r#"[{"library":1},{"library":"true"},{"library":false}]"#,
        r#"[{"library":true,"library":false},{"library":false,"library":true}]"#,
        r#"[{"library":true,"name":"old","name":7,"chain":{}}]"#,
        r#"[{"library":true,"name":"A","chain":[{"tag":"column","rows":[["width"," 0px "],["hidden","true"],["opacity","0",2]],"tokens":["0px","0px"," 0px "]}]}]"#,
        r#"[{"library":true,"name":"A","chain":[{"rows":[["bad"],[4,"x"],["a",null],[["a"],"x"],["a",{"z":0}],"word",false,["a","b"]]}]}]"#,
        r#"[{"library":true,"chain":[{"tokens":["x",false,null,{},["bad"],"","a","x"]},{"tokens":["a","b"]}]},{"library":true,"chain":[{"tokens":["x"]}]}]"#,
        r#"[{"library":true,"chain":[{"rows":[["x","\u00a0a\u3000"],["y","\t\n"]],"tag":"é","tokens":["a"]}],"name":"\ud83d\ude00"}]"#,
        r#"[{"\u006cibrary":true,"name":"q\"uote","chain":[{"rows":[["",""]],"tokens":["x\u0000y"]}]}]"#,
        r#"[{"library":true,"chain":[{"tag":"ok","rows":false,"tokens":1}],"chain":[{"tag":"last","rows":[["a","v"]]}]}]"#,
    ] {
        let value: serde_json::Value = serde_json::from_str(s).unwrap();
        let chains = SlotChains::from_ir(&value);
        let mut rows = Vec::new();
        for chain in &chains.chains {
            put(&mut rows, 1, &chain.component);
            for (tag, attrs) in &chain.nodes {
                put(&mut rows, 2, tag);
                for (key, value) in attrs {
                    put(&mut rows, 3, key);
                    put(&mut rows, 4, value);
                }
            }
        }
        let mut index = Vec::new();
        let mut pairs: Vec<_> = chains.by_token.iter().collect();
        pairs.sort_by_key(|(k, _)| *k);
        for (key, ids) in pairs {
            for &id in ids {
                put(&mut index, id as u32, key);
            }
        }
        println!("ir\t{s}\t{rows:?}\t{index:?}");
    }
}
