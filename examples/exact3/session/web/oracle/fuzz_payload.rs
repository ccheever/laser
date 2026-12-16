fn payload_cases(count: u32) -> u32 {
    use exact_session_host::{Answer, Answered};
    let mut seed = 0x9543_031b_565b_b217u64;
    let mut payload = k::SwPayload::default();
    let mut text = Vec::new();
    let mut typed = 0;
    for i in 0..count {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let number = seed.to_string();
        let value = [
            "0",
            "-0",
            "-1",
            "1.0",
            "1e0",
            "18446744073709551616",
            "18446744073709551615",
            "null",
            "[]",
            "true",
            "{}",
            "\"0\"",
            &number,
            &number,
            &number,
            &number,
        ];
        let select = |shift: u32| value[((seed >> shift) & 15) as usize];
        let kind = [
            r#""closed""#,
            r#""revisions""#,
            r#""rela\u0075nched""#,
            r#""url""#,
            r#"{"texts":[]}"#,
            "false",
            r#""Closed""#,
            r#""01234567890123456""#,
        ][i as usize % 8];
        let string = [
            r#""a\"b\\c""#,
            r#""\u0000\ud83d\ude00""#,
            r#""""#,
            "false",
            "{}",
            "[]",
            "null",
            r#""好""#,
        ][(seed >> 28) as usize % 8];
        let last = match (seed >> 48) % 12 {
            0 => r#","at":{}"#,
            1 => r#","at":[{"applied":9,"presented":2}]"#,
            2 => r#","result":{"ignored":null,"Ok":"closed"}"#,
            3 => r#","result":{"Ok":"closed","Err":0}"#,
            4 => r#","result":{"Ok":"closed","Ok":false}"#,
            5 => r#","result":[{"Ok":"closed"}]"#,
            6 => r#","port":null,"offer_url":false"#,
            7 => r#","at":{"applied":0,"presented":1}"#,
            _ => "",
        };
        let line = format!(
            r#"{{"port":1,"p\u006frt":{},"candidate_port":{},"offer":{},"at":{{"applied":{},"ignored":{{"presented":9}},"presented":{}}},"result":{{"Ok":{kind}}},"offer_url":{string},"error":{string},"inputRefusal":{string},"hidden":{{"offer":1,"at":{{}}}}{last}}}"#,
            select(0),
            select(4),
            select(8),
            select(12),
            select(16)
        );
        let v: Value = serde_json::from_str(&line).unwrap();
        text.resize(line.len(), 0);
        assert!(
            k::sw_payload(line.as_bytes(), &mut [0; 15], &mut text, &mut payload).unwrap(),
            "{line}"
        );
        let p = payload;
        for (actual, expected) in [
            (p.port, &v["port"]),
            (p.candidate, &v["candidate_port"]),
            (p.offer, &v["offer"]),
            (p.applied, &v["at"]["applied"]),
            (p.presented, &v["at"]["presented"]),
        ] {
            assert_eq!(
                (actual.present != 0).then_some(actual.value),
                expected.as_u64(),
                "{line}"
            );
        }
        for (span, key) in [
            (p.url, "offer_url"),
            (p.refusal, "inputRefusal"),
            (p.error, "error"),
        ] {
            let start = span.start as usize;
            let actual = (start != 0)
                .then(|| std::str::from_utf8(&text[start..start + span.size as usize]).unwrap());
            assert_eq!(actual, v[key].as_str(), "{line}");
        }
        let expected = match serde_json::from_value::<Answer>(v)
            .ok()
            .and_then(|a| a.result.ok())
        {
            Some(Answered::Closed) => 1,
            Some(Answered::Revisions) => 2,
            Some(Answered::Relaunched) => 3,
            _ => 0,
        };
        assert_eq!(p.answer, expected, "{line}");
        typed += u32::from(expected != 0);
    }
    assert!(typed > 0 && typed < count);
    typed
}
