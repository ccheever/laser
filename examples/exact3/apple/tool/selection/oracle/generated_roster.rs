// Exercise partial tokens, schema errors, misplaced delimiters and byte
// columns against the exact worker response type, including invalid UTF-8.
fn generated_rosters() -> (usize,usize) {
    let seeds:&[&[u8]]=&[
        br#"[["x",1]]"#,br#"[["a",2],["b",5]]"#,br#"[[false,1]]"#,b"[[3]]",
        br#"["\n"]"#,b"[[null]]",br#"[["x",2,"#,br#"[["x",2, "#,b"[[\"x\",2,\n",
        br#"["\""]"#,br#"[["a","f\"\u0300\\x"]]"#,br#"[["z",-99999999999999999999]]"#,
    ];
    let mut cases=std::collections::BTreeSet::new();
    for &s in seeds {
        for i in 0..=s.len() {
            cases.insert(s[..i].to_vec());
        }
        for i in 0..s.len() {
            for &c in b"\0\"[,.e-1][\n\t \\f+\x80" {
                let mut raw=s.to_vec();
                raw[i]=c;
                cases.insert(raw);
            }
        }
    }
    let mut errors=0;
    let mut scratch=[0;128];
    let mut dst=[0;512];
    let mut pairs=[0;128];
    for s in &cases {
        let result=serde_json::from_slice::<Vec<(String,usize)>>(s);
        let count=k::at_selection_drawer_roster(s,&mut scratch,&mut pairs).unwrap();
        if let Ok(ref rows)=result {
            assert_eq!(count,rows.len() as i64,"{s:?}");
            for ((name,arity),r) in rows.iter().zip(pairs.chunks_exact(3)) {
                assert_eq!(name.as_bytes(),&scratch[r[0] as usize..r[1] as usize]);
                assert_eq!(*arity as u64,r[2]);
            }
        } else {
            assert_eq!(count,-2,"{s:?}");
            errors+=1;
        }
        let expected=result.err().map(|e|format!("worker: {e}")).unwrap_or_default();
        let n=k::at_selection_drawer_error(s,b"worker: ",&mut scratch,&mut dst).unwrap();
        assert_eq!(n,expected.len() as i64,"{s:?}");
        assert_eq!(&dst[..n as usize],expected.as_bytes(),"{s:?}");
    }
    (cases.len(),errors)
}
