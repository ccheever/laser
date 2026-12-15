fn exercise(n: u32) {
    let mut seed = 0xc00c0ffee_u64;
    for i in 0..n {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let bytes = seed.to_le_bytes();
        let id = &bytes[..(seed % 9) as usize];
        assert_eq!(
            k::sw_id(id).unwrap(),
            !id.is_empty()
                && id
                    .iter()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_#".contains(b)),
            "id {i} {id:?}"
        );
        let hash = format!("{seed:016x}").repeat(4);
        let part = if i % 5 == 0 { "p\\u0061rts" } else { "parts" };
        let mut doc = format!(
            r#"{{"x":[null,false,{{"k":{seed}}}],"{}":{{"browser":{{"sha256":"{}"}}}}}}"#,
            part, hash
        )
        .into_bytes();
        let p = (seed as usize >> 8) % doc.len();
        match i % 10 {
            0 => {
                doc[p] = bytes[5];
            }
            1 => {
                doc.truncate(p);
            }
            2 => {
                doc.insert(p, bytes[4]);
            }
            3 => {
                doc.remove(p);
            }
            4 => {
                doc.pop();
                doc.extend_from_slice(b",\"parts\":null}");
            }
            5 => {
                doc.extend_from_slice(b" \r\n");
            }
            6 => {
                doc[p] = b'\\';
            }
            7 => {
                doc[p] = b'\n';
            }
            8 if i % 1000 == 8 => {
                let depth = (seed % 132) as usize;
                doc = [vec![b'['; depth], doc, vec![b']'; depth]].concat();
            }
            _ => {}
        }
        compare_manifest(i, &doc);
    }
}

fn compare_manifest(i: u32, doc: &[u8]) {
    let mut pin = [0; 64];
    let mut decoded = [0; 64];
    let expected = match serde_json::from_slice::<Value>(doc) {
        Err(_) => 2,
        Ok(v) => match v["parts"]["browser"]["sha256"].as_str() {
            Some(s)
                if s.len() == 64
                    && s.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
            {
                decoded.copy_from_slice(s.as_bytes());
                0
            }
            _ => 1,
        },
    };
    let got = k::sw_manifest(doc, &mut pin).unwrap();
    assert_eq!(got, expected, "manifest {i} {doc:?}");
    if got == 0 {
        assert_eq!(pin, decoded, "pin {i} {doc:?}");
    }
}

// Generate text directly so serde's map construction cannot erase a
// duplicate member before the comparison. Retain the byte-edit corpus.
fn manifest_shapes(n: u32) -> u32 {
    let mut seed = 0x4a37_c109_e2d0_81f6u64;
    let mut completed = 0;
    for i in 0..n {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = format!("{seed:016x}").repeat(4);
        let b = format!("{:016x}", !seed).repeat(4);
        let key = if seed & 1 == 0 {
            "sha256"
        } else {
            r"sh\u0061256"
        };
        let value = match (seed >> 5) % 8 {
            0 => "null".to_owned(),
            1 => "17".to_owned(),
            2 => "true".to_owned(),
            3 => format!(r#""{}""#, a.to_uppercase()),
            4 => format!(r#"["{a}"]"#),
            5 => format!(r#"{{"x":"{a}"}}"#),
            _ => format!(r#""{a}""#),
        };
        let leaf = format!(r#"{{"{key}":"{b}"}}"#);
        let mut nested = leaf.clone();
        for level in 0..((seed >> 18) % 5) {
            nested = if seed & (1 << (level + 24)) == 0 {
                format!("[{nested}]")
            } else {
                format!(r#"{{"x":{nested}}}"#)
            };
        }
        let browser = match i % 8 {
            0 => format!(r#"{{"{key}":{value},"x":"{b}"}}"#),
            1 => format!(r#"{{"sha256":"{a}","x":{nested}}}"#),
            2 => format!(r#"{{"sha256":"{a}","{key}":{value}}}"#),
            3 => format!(r#"{{"x":{nested}}}"#),
            4 => format!("[{nested}]"),
            5 => format!(r#"{{"{key}":{value},"sha256 ":"{b}"}}"#),
            6 => format!(r#"{{"sha256":{nested},"{key}":"{a}"}}"#),
            _ => nested,
        };
        let parts = format!(r#"{{"browser":{browser}}}"#);
        let doc = match (seed >> 30) % 6 {
            0 => format!(r#"{{"parts":{parts},"p\u0061rts":null}}"#),
            1 => format!(r#"{{"parts":{{"browser":{leaf},"browser":{browser}}}}}"#),
            2 => format!(r#"{{"parts":{parts},"x":{{"parts":{parts}}}}}"#),
            3 => format!(r#"{{"x":{{"parts":{parts}}}}}"#),
            _ => format!(r#"{{"parts":{parts}}}"#),
        };
        let end = if i % 23 == 0 {
            (seed >> 8) as usize % doc.len()
        } else {
            doc.len()
        };
        compare_manifest(i, &doc.as_bytes()[..end]);
        completed += 1;
    }
    completed
}
