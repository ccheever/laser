// Compiled beside the unchanged Rust page and template helpers at -O.
use web_sources_abi as k;

fn compare(label: &str, input: &[u8], want: Checked<String>, buf: &mut [u8], n: i64) {
    let ok = n >= 0;
    let size = if ok {
        n
    } else {
        k::web_sources_error(n, buf).unwrap()
    };
    assert!(size >= 0, "{label} {input:?} unexpected status {n}");
    let s = std::str::from_utf8(&buf[..size as usize]).unwrap();
    assert_eq!(
        if ok { Ok(s) } else { Err(s) },
        want.as_deref().map_err(String::as_str),
        "{label} {input:?}"
    );
}

fn decode(data: &[u8]) {
    let mut pc = 0;
    for ins in plan_oracle::bytecode::instructions(data) {
        let mut row = [0; 6];
        let rc = k::project::plan_code_decode(data, u32::try_from(pc).unwrap(), &mut row).unwrap();
        match ins {
            Err(err) => {
                assert!(
                    rc != 0 && pc == err.pc,
                    "malformed {data:?} at {pc} {row:?}"
                );
                return;
            }
            Ok(i) => {
                assert_eq!(rc, 0, "{data:?} at {pc}");
                assert_eq!(i.pc, pc, "{data:?}");
                assert_eq!(row[1], i.op as u64, "{data:?}");
                assert_eq!(row[2..5], i.args, "{data:?}");
                if i.number.is_nan() {
                    assert!(f64::from_bits(row[5]).is_nan(), "{data:?}")
                } else {
                    assert_eq!(row[5], i.number.to_bits(), "{data:?}")
                }
                pc = row[0] as usize;
            }
        }
    }
    assert_eq!(pc, data.len(), "{data:?}");
}

fn message(code: i64, want: String) {
    let mut dst = [0; 512];
    let n = k::web_sources_error(code, &mut dst).unwrap();
    assert_eq!(
        &dst[..usize::try_from(n).unwrap()],
        want.as_bytes(),
        "{code}"
    );
    assert_eq!(
        k::web_sources_error(code, &mut dst[..want.len() - 1]).unwrap(),
        -1
    );
}

fn main() {
    messages();
    message(-70, carrier(Carrier::SecretHeader).unwrap_err().to_owned());
    for (base, start, end) in [
        (
            -11,
            "const row=resources[index],enabled=f.gate(item)",
            "\n        return index;",
        ),
        (-37, "function gates(){", "/*resource.gates.end*/"),
        (-49, "function scalar(", "function snapshot("),
    ] {
        for (i, mut s) in [String::new(), start.to_owned(), format!("{end}{start}")]
            .into_iter()
            .enumerate()
        {
            message(
                base - i64::try_from(i).unwrap(),
                replace_section(&mut s, start, end, "").unwrap_err(),
            );
        }
    }
    for value in [0, u64::from(u32::MAX), u64::from(u32::MAX) + 1, u64::MAX] {
        assert_eq!(
            k::web_sources_count(value).unwrap(),
            u32::try_from(value).map_or(-3, i64::from)
        );
    }
    let mut seed = 0x14900190_u64;
    let mut draw = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed as usize) % n
    };
    let mut dst = vec![0; 131072];
    let names = ["x", "κ", "", "x", "a\nb"];
    let mut offsets = vec![0];
    for name in names {
        offsets.push(offsets.last().unwrap() + u32::try_from(name.len()).unwrap());
    }
    let raw = names.concat();
    let parts = [
        "{x}",
        "{}",
        "{κ}",
        "{secret:token}",
        "{{x}}",
        "{a\nb}",
        "{missing}",
        "}",
        "{",
        "\n",
        "-->",
        "<",
        "💡",
        "\u{2028}",
        "\"",
        "\\",
        "\0",
        "/a~1b",
        "",
    ];
    let hooks=[
        "for(const r of resources){const enabled=r.gate();if(enabled!==r.enabled){",
        "else if(r.enabled!==before[index]||forced.has(index))",
        "resources:resources.map(r=>(",
        "...saved.resources);",
        "row.active=null;row.pending=false;row.failed=!success;row.failure=answer.failure||null;if(success)row.value=answer.value;",
        "for(const entry of wanted)if(!entry.capability){",
        "if(!f.entries)return;",
    ];
    let mut counts = [0usize; 10];
    let (mut buf, mut tmp) = (dst.clone(), dst.clone());
    for i in 0..1_000_000usize {
        let mut bytes = [0; 24];
        bytes[0] = i as u8;
        for b in &mut bytes[1..] {
            *b = draw(256) as u8;
        }
        decode(&bytes[..1 + draw(bytes.len())]);
        counts[0] += 1;
        let mut s = String::new();
        if i % 1024 == 0 {
            s.push_str(&"q".repeat([158, 159, 160, 161, 4096][draw(5)]));
            s.push_str("-->💡");
        }
        if i % 7 != 0 {
            s.push(char::from(bytes[2]));
        }
        for _ in 0..draw(9) {
            s.push_str(parts[draw(parts.len())]);
        }
        if i % 3 == 0 {
            s.push_str(&format!("{i:x}"));
        }
        for url in [false, true] {
            let n = k::web_sources_expand(s.as_bytes(), raw.as_bytes(), &offsets, url, &mut dst)
                .unwrap();
            compare(
                "template",
                s.as_bytes(),
                template(&s, &names, url),
                &mut dst,
                n,
            );
            counts[1 + url as usize] += 1;
        }
        let n = k::web_sources_selected(s.as_bytes(), b"v", &mut dst).unwrap();
        compare(
            "selected",
            s.as_bytes(),
            Ok(selected(&Plan(&s), 0, "v")),
            &mut dst,
            n,
        );
        counts[3] += 1;
        let app = draw(2) == 1;
        let keyed = draw(2) == 1;
        let mut input = s.clone();
        let start = "const row=resources[index],enabled=f.gate(item)";
        let end = "\n        return index;";
        for _ in 0..draw(3) {
            input.push_str(start)
        }
        for _ in 0..draw(3) {
            input.push_str(end)
        }
        if i % 5 == 0 {
            input.insert_str(0, end);
        }
        let mut gates = input.clone();
        let want = pages::members(&mut gates, app).map(|_| gates);
        let n = k::web_sources_members(input.as_bytes(), app as u8, &mut dst).unwrap();
        compare("members", input.as_bytes(), want, &mut dst, n);
        counts[4] += 1;
        let mut wire = s.clone();
        let fault = draw(10);
        for (j, h) in hooks.iter().enumerate() {
            if j == fault {
                wire.push_str(&h[..draw(h.len())]);
                if draw(2) == 1 {
                    wire.push_str(h);
                    wire.push_str(h);
                }
            } else {
                wire.push_str(h);
            }
        }
        let n =
            k::web_sources_pages_emit(wire.as_bytes(), keyed as u8, app as u8, &mut dst).unwrap();
        compare(
            "wire",
            wire.as_bytes(),
            pages::wire(wire.clone(), keyed, app),
            &mut dst,
            n,
        );
        counts[5] += 1;
        let bad = &bytes[..1 + draw(12)];
        let got = k::web_sources_expand(bad, b"", &[0], false, &mut dst).unwrap();
        match std::str::from_utf8(bad) {
            Err(_) => assert_eq!(got, -2, "{bad:?}"),
            Ok(t) => compare("bytes", bad, template(t, &[], false), &mut dst, got),
        }
        counts[6] += 1;
        requests::trial(i, &s, &bytes, &mut dst, &mut buf, &mut tmp);
        counts[7] += 1;
        packed(i, &bytes, &s, &mut dst);
        counts[8] += 1;
        shapes::trial(i, &bytes, &s, &mut dst, &mut tmp);
        counts[9] += 1;
    }
    for (key, n) in [
        "bytecode",
        "header_template",
        "url_template",
        "selected",
        "members",
        "pages_emit",
        "template_bytes",
        "request",
        "placeholder",
        "decode",
    ]
    .into_iter()
    .zip(counts)
    {
        println!("{key} {n}")
    }
}
