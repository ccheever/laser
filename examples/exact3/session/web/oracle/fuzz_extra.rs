fn exercise(n: u32) {
    let mut seed = 0xc00c0ffee_u64;
    let mut pin = [0; 64];
    let mut decoded = [0; 64];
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
        let expected = match serde_json::from_slice::<Value>(&doc) {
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
        let got = k::sw_manifest(&doc, &mut pin).unwrap();
        assert_eq!(got, expected, "manifest {i} {doc:?}");
        if got == 0 {
            assert_eq!(pin, decoded, "pin {i} {doc:?}");
        }
    }
}
