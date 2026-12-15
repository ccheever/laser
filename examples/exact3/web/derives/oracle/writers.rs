mod validation {
    include!("validation_body.rs");
    // Continue the pinned validator epilogue with a boot-only input.
    pub fn boot(id: usize, text: &str) -> String {
        let plan = Fixture {
            facts: Settings { development: false },
        };
        validators(
            &plan,
            &[id],
            vec![],
            BTreeMap::new(),
            format!("{text};"),
            true,
        )
        .unwrap()
        .2
    }
}

include!(env!("ABI"));

fn generated() {
    let mut state = 0xb32a_5501u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let mut dst = vec![0; 16384];
    let parts = [
        "",
        "é",
        "𝄞",
        "\0",
        "\r\n",
        "k",
        "v,i",
        "s0",
        "(()=>",
        ")",
        "[",
        "]",
        "?.[4]",
        "d0('');",
        "items.slice(2)",
        "{}",
        "return",
        "indices",
        "\u{b}",
    ];
    let mut invalid = 0;
    let mut trials = 0;
    for i in 0..1_000_000 {
        let draw = next();
        let id = next() % 13;
        let flags = [0, 1, 3, 7, 8][draw as usize % 5]
            | (draw & 96)
            | if draw & 64 == 0 { draw & 16 } else { 0 };
        let mut bytes = Vec::new();
        for _ in 0..next() % 9 {
            bytes.extend_from_slice(parts[next() as usize % parts.len()].as_bytes());
        }
        if i % 4093 == 0 {
            bytes.resize(4096, b'x');
        }
        if i % 7 == 0 {
            bytes.push((i % 256) as u8);
        }
        let check = |got: i64, buf: &[u8], want: Option<&str>| {
            let n = want.map_or(-2, |s| s.len() as i64);
            assert_eq!(got, n, "trial {i} id {id} flags {flags} input {bytes:?}");
            if let Some(want) = want {
                assert_eq!(
                    &buf[..got as usize],
                    want.as_bytes(),
                    "trial {i} id {id} flags {flags} input {bytes:?}"
                );
            }
        };
        let text = std::str::from_utf8(&bytes).ok();
        if text.is_none() {
            invalid += 1;
        }
        let expected = text.map(|s| reference(flags, id, Some(s.into())));
        let n = web_derives_call(id, flags & 15, 2, 0, &bytes, &mut dst).unwrap();
        check(n, &dst, expected.as_ref().map(|(s, _)| s.as_str()));
        let n = web_derives_definition(
            id,
            flags,
            &bytes,
            &bytes,
            b"\"label\"",
            b"[s0,v]",
            &[1, 3],
            &mut dst,
        )
        .unwrap();
        check(
            n,
            &dst,
            expected.as_ref().map(|(_, s)| s.as_deref().unwrap()),
        );
        let n = web_derives_validation(
            2,
            false,
            &[id, 3, 0, bytes.len() as u32],
            &[],
            &bytes,
            &mut dst,
        )
        .unwrap();
        check(
            n,
            &dst,
            text.map(|s| validation::boot(id as usize, s)).as_deref(),
        );
        trials += 1;
    }
    println!("{trials} {invalid}");
}
