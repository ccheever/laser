use super::*;
include!(concat!(env!("TMPDIR"), "/abi/hooks.rs"));
fn compare(out: &[u8], len: i64, expected: &str, label: &str, seed: u64) {
    let want = expected.as_bytes();
    if len != want.len() as i64 || &out[..len as usize] != want {
        let i = out
            .iter()
            .zip(want)
            .position(|(a, b)| a != b)
            .unwrap_or(want.len().min(len.max(0) as usize));
        panic!(
            "{label} seed {seed:#x}, byte {i}, K {len} {:?}, Rust {} {:?}",
            String::from_utf8_lossy(&out[i.saturating_sub(30)..(i + 100).min(out.len())]),
            want.len(),
            String::from_utf8_lossy(&want[i.saturating_sub(30)..(i + 100).min(want.len())])
        );
    }
}
pub fn run() {
    let mut d = vec![0; 65536];
    let mut state = 0x11720110u64;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        state
    };
    let mut checks = 0;
    let audit = option_env!("EXACT_CONTROL_AUDIT").is_some();
    let alphabet = [
        "",
        ".value",
        "\n",
        "\r\n",
        "β",
        "👍",
        ".checked",
        ".selectedIndex",
        "_",
        "9",
        "Z",
        ".",
        "'",
        "\0",
        "\t",
        "é",
        "\u{301}",
        "/*control.*/",
        "\"",
        "<>&",
        "\\",
        "/*control.x*/",
        "a",
        "\u{200b}",
        "/*control.x*",
    ];
    let mut samples = 0u64;
    let mut presses = 0u64;
    let mut runtime_errors = 0u64;
    let names = [
        "press",
        "input",
        "mount",
        "attrs",
        "record",
        "native-view",
        "window-children",
        "inert",
        "click",
        "focus",
        "placement",
        "selection",
        "remove",
        "after-patch",
    ];
    for i in 0..1_000_000 {
        samples += 1;
        // Do not let the LCG low bit and the variable token count
        // force every subsequent refusal into the same presses mode.
        let seed = next().rotate_right(27);
        let mut text = String::new();
        for _ in 0..seed % 8 {
            text.push_str(alphabet[(next() >> 32) as usize % alphabet.len()]);
        }
        if i < 256 {
            let byte = [i as u8];
            if let Ok(s) = std::str::from_utf8(&byte) {
                text.push_str(s);
            } else {
                assert_eq!(
                    web_hooks_runtime(0, &[], &byte, &[], &[], &[], &[], &[], &[], &[], &mut d)
                        .unwrap(),
                    -2
                );
                assert_eq!(web_hooks_error(&byte, &mut d).unwrap(), -2);
                assert_eq!(web_hooks_owned(&byte, audit, &mut d).unwrap(), -2);
                assert_eq!(web_hooks_parts(&byte, &[], &mut d).unwrap(), -2);
                assert_eq!(
                    web_control_emit(0, 0, 0, &byte, &[], &[], &mut d).unwrap(),
                    -2
                );
            }
        }
        let input = text.as_bytes();
        let mut check = |n: i64, d: &[u8], s: &str, what: &str| {
            compare(d, n, s, what, seed);
            checks += 1;
        };
        check(
            web_hooks_owned(input, audit, &mut d).unwrap(),
            &d,
            &owned(&text),
            "audit",
        );
        check(
            web_hooks_payload(seed as u32, input, audit, &mut d).unwrap(),
            &d,
            &emission::routed_payload(seed as u32, &text),
            "payload",
        );
        let mut html = String::new();
        textarea_markup(&mut html, Some(&text));
        check(
            web_control_emit(0, 0, 0, input, &[], &[], &mut d).unwrap(),
            &d,
            &html,
            "textarea",
        );
        let row = RowHooks {
            retire: text.clone(),
            ..Default::default()
        };
        check(
            web_hooks_remove(input, &mut d).unwrap(),
            &d,
            &row.remove(),
            "remove",
        );
        check(
            web_control_emit(6, 0, 0, input, input, &[], &mut d).unwrap(),
            &d,
            &drain_button(&text, &text),
            "drain_button",
        );
        let mask = seed >> 20;
        let flags = mask | ((audit as u64) << 46);
        let mode = seed as u32 & 1;
        presses += u64::from(mode);
        let refused = [
            "",
            "tru",
            "true",
            "truee",
            "true\0",
            "trueπ",
            "TRUE",
            "truf",
            "false",
            "refused",
            "verdict!=='Accepted'",
            &text,
        ][(seed >> 8) as usize % 12];
        let h = hot(mask);
        let mut js = String::new();
        h.finish_adoption(&mut js, mode != 0, refused);
        check(
            web_control_emit(5, flags, mode, refused.as_bytes(), &[], &[], &mut d).unwrap(),
            &d,
            &js,
            "finish_adoption",
        );
        check(
            web_control_emit(7, flags, 0, &[], &[], &[], &mut d).unwrap(),
            &d,
            h.retire(),
            "retire",
        );
        // Inject a second, later anchor into an earlier expansion. The first
        // ambiguous replacement and its diagnostic must both agree.
        let f = (seed >> 32) as u32 & 31;
        let row = RowHooks {
            stable_focus: f & 1 != 0,
            row_input: f & 2 != 0,
            native_views: f & 4 != 0,
            window_items: f & 8 != 0,
            window_rows: f & 16 != 0,
            retire: text.clone(),
            attrs: text.clone(),
            record: text.clone(),
            press: if seed & 16 == 0 {
                "/*control.input*/"
            } else {
                "node._press(e)"
            },
            ..Default::default()
        };
        let argument = if seed & 32 != 0 {
            format!(
                "{text}/*control.{}*/",
                names[2 + (seed as usize >> 16) % 12]
            )
        } else {
            text.clone()
        };
        let n = web_hooks_runtime(
            f,
            row.press.as_bytes(),
            argument.as_bytes(),
            row.mount.as_bytes(),
            input,
            input,
            input,
            input,
            input,
            row.after_patch.as_bytes(),
            &mut d,
        )
        .unwrap();
        match row.runtime(&argument, &text, &text) {
            Ok(s) => check(n, &d, &s, "runtime"),
            Err(e) => {
                runtime_errors += 1;
                let at = usize::try_from(-4 - n).unwrap();
                check(
                    web_hooks_error(names[at].as_bytes(), &mut d).unwrap(),
                    &d,
                    &e,
                    "runtime refusal",
                );
            }
        }
        let diagnostic = parts("", &[(&text, "")]).unwrap_err();
        check(
            web_hooks_error(input, &mut d).unwrap(),
            &d,
            &diagnostic,
            "anchor diagnostic",
        );
        let name = if seed & 128 != 0 { "x" } else { &text };
        let anchor = format!("/*control.{name}*/");
        let source = match (seed >> 8) % 4 {
            0 => String::new(),
            1 => anchor.repeat(2),
            2 => format!("{text}{anchor}!"),
            _ => anchor,
        };
        let mut packed = Vec::from((name.len() as u32).to_le_bytes());
        packed.extend((text.len() as u32).to_le_bytes());
        packed.extend(name.as_bytes());
        packed.extend(input);
        let n = web_hooks_parts(source.as_bytes(), &packed, &mut d).unwrap();
        match parts(&source, &[(name, &text)]) {
            Ok(s) => check(n, &d, &s, "parts"),
            Err(e) => {
                assert_eq!(n, -4, "{source:?}, {text:?}");
                check(
                    web_hooks_error(name.as_bytes(), &mut d).unwrap(),
                    &d,
                    &e,
                    "error",
                );
            }
        }
    }
    println!(
        "generated audit={audit} samples={samples} presses={presses} runtime_errors={runtime_errors} checks={checks}"
    );
    let mut masks = 0;
    let mut comparisons = 0;
    for _ in 0..4096 {
        masks += 1;
        let seed = next();
        let mask = (seed & ((1 << 44) - 1)) | 1;
        let flags = mask | ((audit as u64) << 46);
        let mut h = hot(mask);
        let reader = [0, 257, 514, 3, 4, 5][(seed >> 48) as usize % 6];
        use text::Reader::*;
        h.reader = match reader {
            0 => Some(Single),
            257 => Some(Multi(1)),
            514 => Some(Either(2)),
            3 => Some(Absent),
            4 => Some(Mixed),
            _ => None,
        };
        let mode = (seed >> 60) as u32;
        let first = mode & 1 != 0;
        let second = mode & 2 != 0;
        let third = mode & 4 != 0;
        let mut boot = String::new();
        h.boot_turn(&mut boot, first, second, third);
        for (op, s) in [
            (8, h.activation_body(first).unwrap()),
            (9, h.bootstrap(first, second).unwrap()),
            (4, boot),
        ] {
            let n = web_control_emit(op, flags, mode, &[], &[], &[], &mut d).unwrap();
            comparisons += 1;
            compare(&d, n, &s, &format!("op {op} mask {mask:#x}"), seed);
        }
        let row = h.rows("end;", first);
        for (i, s) in [
            row.attrs.as_str(),
            &row.record,
            &row.binding,
            row.rebind.as_deref().unwrap_or_default(),
            &row.listeners,
            row.press,
            row.click,
            &row.retire,
        ]
        .into_iter()
        .enumerate()
        {
            let n = web_hooks_rows(flags, reader, i as u32, b"end;", &mut d).unwrap();
            comparisons += 1;
            compare(&d, n, s, &format!("row {i}"), seed);
        }
        let mut page = String::from("π");
        let cold_mask = seed & 0x7ffff;
        let ids = [0, 42, u32::MAX];
        cold_doors(&mut page, cold(cold_mask), &ids, first, second);
        let n = web_control_emit(1, cold_mask, mode, "π".as_bytes(), &[], &ids, &mut d).unwrap();
        comparisons += 1;
        compare(&d, n, &page, "doors", seed);
        let n = web_control_emit(3, cold_mask, 0, &[], &[], &[], &mut d).unwrap();
        comparisons += 1;
        compare(&d, n, &cold(cold_mask).activation(), "activation", seed);
    }
    println!("generated masks={masks} comparisons={comparisons}");
}
