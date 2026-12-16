include!("fuzz_controls.rs");
fn wire_cases(n: u32) -> serde_json::Value {
    use exact_session_host::{read_reply, revision_of, BuildInput, SourceSplice};
    use sha2::{Digest, Sha256};
    use std::io::Cursor;
    let mut seed = 0x9d75_87d8u64;
    let keys = [
        "recoverEdit",
        "recoveryPending",
        "editAcknowledged",
        "editDeferred",
        "editAbsent",
        "replayReady",
        "replaySettled",
        "staleSelection",
        "missingInput",
        "inputRefusal",
        "error",
    ];
    let values = [
        "null",
        "true",
        "false",
        "1",
        "[]",
        r#""\u0065""#,
        r#"{"accepted":true}"#,
    ];
    let mut valid = 0;
    let mut applied = 0;
    let mut finished = 0;
    for i in 0..n {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let bytes = seed.to_le_bytes();
        let choose = |j: usize| values[bytes[j] as usize % values.len()];
        let tag = keys[bytes[0] as usize % keys.len()];
        let capture = if bytes[4] & 1 == 0 {
            "typeCapture"
        } else {
            "t\\u0079peCapture"
        };
        let mut doc=format!(r#"{{"name":"app-{seed}\u00e9","{tag}":true,"{capture}":{{"secure":{},"accepted":{}}},"{tag}":{}}}"#,choose(1),choose(2),choose(3)).into_bytes();
        let p = (seed as usize >> 8) % doc.len();
        match i % 12 {
            0 => doc[p] = bytes[5],
            1 => doc.truncate(p),
            2 => doc.insert(p, bytes[6]),
            3 => {
                doc.remove(p);
            }
            4 => {
                doc.pop();
                doc.extend_from_slice(br#","typeCapture":null,"name":false}"#);
            }
            5 => doc.extend_from_slice(b" \n\r"),
            6 => doc[p] = b'\\',
            7 => {
                let depth = bytes[7] as usize % 132;
                doc = [vec![b'['; depth], doc, vec![b']'; depth]].concat();
            }
            8 => {
                doc.pop();
                doc.extend_from_slice(
                    br#","na\u006de":"\ud83c\udf33","typeCapture":{"secure":true}}"#,
                );
            }
            9 => doc = bytes[..p % 9].to_vec(),
            _ => {}
        }
        let parsed = serde_json::from_slice::<Value>(&doc).ok();
        let mut words = [99; 15];
        assert_eq!(
            k::sw_fields(&doc, &mut words).unwrap(),
            parsed.is_some(),
            "reply {i} {doc:?}"
        );
        if let Some(v) = &parsed {
            valid += 1;
            let mut want = [0; 15];
            for (j, key) in keys.iter().enumerate() {
                want[j + 1] = if j < 9 {
                    v[key] == true
                } else {
                    v[key].is_string()
                } as u32;
            }
            want[12] = v.get("typeCapture").is_some() as u32;
            for (j, key) in ["secure", "accepted"].iter().enumerate() {
                want[j + 13] = v["typeCapture"][key].as_bool().map_or(0, |x| 1 + x as u32);
            }
            assert_eq!(words, want, "fields {i} {doc:?}");
        }
        let expected = parsed.as_ref().and_then(|v| v["name"].as_str());
        let mut name = vec![0; doc.len()];
        let len = k::ses_sources_manifest(&doc, &mut name).unwrap();
        assert_eq!(
            len,
            expected.map_or(-1, |s| s.len() as i64),
            "name {i} {doc:?}"
        );
        if let Some(s) = expected {
            assert_eq!(&name[..len as usize], s.as_bytes());
        }
        let chunk = &bytes[..(seed % 9) as usize];
        let mut reader = Cursor::new(chunk);
        let previous = bytes[1] as usize % 8;
        let mut line = vec![0; previous];
        let read = read_reply(&mut reader, &mut line).unwrap();
        let step = k::sw_chunk(previous as u64, chunk, 0).unwrap();
        assert_eq!(step as u32 as usize, read);
        assert_eq!(reader.position(), read as u64);
        let state = if line.is_empty() {
            3
        } else if chunk.is_empty() || line.ends_with(b"\n") {
            1
        } else {
            0
        };
        assert_eq!(step >> 32, state, "framing {i} {chunk:?}");
        let before = format!("{:x}\né🌳", seed);
        let start = if i % 3 == 0 {
            before.len() - 4
        } else {
            bytes[2] as usize % (before.len() + 2)
        };
        let was = if i % 3 == 0 { "🌳" } else { "" };
        let written = if i % 5 == 0 { "" } else { "ê" };
        let mut after = before.clone();
        if before.get(start..start + was.len()) == Some(was) {
            after.replace_range(start..start + was.len(), written);
        }
        let digest = if i % 7 == 0 {
            String::new()
        } else {
            format!("{:x}", Sha256::digest(after.as_bytes()))
        };
        let splice = SourceSplice {
            file: "app.contract".into(),
            start,
            was: was.into(),
            written: written.into(),
            after_sha256: digest,
        };
        let mut buf = [0; 64];
        let mut range = [0; 2];
        let size = k::sw_splice(
            before.as_bytes(),
            was.as_bytes(),
            written.as_bytes(),
            splice.after_sha256.as_bytes(),
            start as u64,
            &mut buf,
            &mut range,
        )
        .unwrap();
        match splice.apply(&before) {
            Err(message) => {
                assert_eq!(size, -2, "splice {i} {before:?} {start} {written:?}");
                let mut reason = [0; 128];
                let n = k::sw_undo_reason(9, splice.file.as_bytes(), &mut reason).unwrap();
                assert_eq!(
                    &reason[..n as usize],
                    message.as_bytes(),
                    "splice refusal {i}"
                );
            }
            Ok(target) => {
                applied += 1;
                assert_eq!(size, target.len() as i64);
                assert_eq!(&buf[..size as usize], target.as_bytes());
                assert_eq!(range, [start as u32, (start + was.len()) as u32]);
            }
        }
        let mut span = [0; 4];
        let input = BuildInput::changed("app.contract", &before, &after);
        let status = k::sw_changed(before.as_bytes(), after.as_bytes(), &mut span).unwrap();
        let chunked=adapted::chunked(&before,&after,1+i%7);
        assert_eq!(chunked,input.as_ref().and_then(|v|v.range),"change {i} {before:?} {after:?}");
        assert_eq!(status, input.is_some() as u32);
        assert_eq!((status == 1).then_some(span), input.and_then(|v| v.range));
        let mut rev = [0; 32];
        let mut delta = [0, 0x1234_5678_90i64];
        assert!(
            k::ses_shift_new(before.as_bytes(), after.as_bytes(), &mut rev, &mut delta).unwrap()
        );
        assert_eq!(
            delta,
            [after.len() as i64 - before.len() as i64, 0x1234_5678_90]
        );
        assert_eq!(&rev[..16], revision_of(&[], before.as_bytes()).as_bytes());
        assert_eq!(&rev[16..], revision_of(&[], after.as_bytes()).as_bytes());
        controls(i, seed, &bytes, &before, &after);
        finished += 1;
    }
    serde_json::json!({"generated_chunked_changes":finished,"each_reply_fields_source_name_chunk_splice_changed_shift":finished,
        "each_command_reopen_resource_revision_source_listener":finished, "valid_replies":valid,"invalid_replies":finished-valid,"valid_splices":applied,"refused_splices":finished-applied})
}
