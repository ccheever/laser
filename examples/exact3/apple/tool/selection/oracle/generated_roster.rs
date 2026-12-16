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

// Compose worker replies independently of the decoder. Cross every byte
// with tuple position, escaping and truncation, including prior valid rows.
fn composed_rosters() -> (usize, usize) {
    let mut random = Random(0x6c61_7365_722d_6174);
    let names = ["", "zero", "β", "𝒦", r#"\n\u0000\t"#, r#"\ud83c\udf52"#,
                 "a very long name with spaces", r#"\"\\\/"#];
    let counts = ["0", "1", "4294967296", "18446744073709551615", "42", "123"];
    let values = ["null", "true", "false", "{}", "[[]]", "\"é\"", "-1", "-0",
                  "1e-1", "0.2", "18446744073709551616", "1e999", "00", "0.", ""];
    let gaps = [" ", "\r\n", "", "\t\n", "\n\n\n ", "\r"];
    let mut errors = 0;
    let mut total = 0;
    let mut scratch = [0u8; 2048];
    let mut pairs = [0u64; 48];
    let mut dst = [0u8; 4096];
    for i in 0..1_000_000 {
        let gap = gaps[random.index(gaps.len())];
        let mut raw = format!("{gap}[").into_bytes();
        for _ in 0..random.index(4) {
            raw.extend_from_slice(b"[\"first\",0],\n");
        }
        let name = names[random.index(names.len())];
        let number = counts[random.index(counts.len())];
        let bad = values[random.index(values.len())];
        let pair = match random.index(8) {
            0 => format!("[{bad},{number}]"),
            1 => format!("[\"{name}\",{gap}{bad}]"),
            2 => format!("[\"{name}\",{number},{gap}{bad}]"),
            3 => bad.to_string(),
            _ => format!("[{gap}\"{name}\"{gap},{gap}{number}{gap}]"),
        };
        raw.extend_from_slice(pair.as_bytes());
        raw.extend_from_slice(b"]");
        match random.index(8) {
            0 => raw.truncate(random.index(raw.len()+1)),
            1 => raw.insert(random.index(raw.len()+1), i as u8),
            2 => { let at = random.index(raw.len()); raw[at] = i as u8; }
            3 => raw.push(i as u8),
            _ => {}
        }
        let result = serde_json::from_slice::<Vec<(String,usize)>>(&raw);
        let count = k::at_selection_drawer_roster(&raw, &mut scratch, &mut pairs).unwrap();
        if let Ok(ref rows) = result {
            assert_eq!(count, rows.len() as i64, "case {i} {raw:?}");
            let mut at = 0;
            for ((name, arity), row) in rows.iter().zip(pairs.chunks_exact(3)) {
                let next = at + name.len();
                assert_eq!(row, &[at as u64, next as u64, *arity as u64], "case {i} {raw:?}");
                assert_eq!(&scratch[at..next], name.as_bytes(), "case {i} {raw:?}");
                at = next;
            }
        } else {
            assert_eq!(count, -2, "case {i} {raw:?}");
            errors += 1;
        }
        let expected = result.err().map(|e|format!("worker: {e}")).unwrap_or_default();
        let n = k::at_selection_drawer_error(&raw, b"worker: ", &mut scratch, &mut dst).unwrap();
        assert!(n >= 0 && &dst[..n as usize] == expected.as_bytes(),
                "case {i} {raw:?}: expected {expected:?}, got {:?} ({n})",
                String::from_utf8_lossy(&dst[..n.max(0) as usize]));
        total += 1;
    }
    (total, errors)
}
