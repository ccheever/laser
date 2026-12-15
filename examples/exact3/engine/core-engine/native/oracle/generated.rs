// Compiled as a sibling of the original private Rust functions in scratch.
#[cfg(test)]
pub(crate) mod ce_generated {
    use super::*;
    use ce_native_abi as k;
    use exact_plan::{EventKind, Value as PlanValue};
    pub(crate) const CASES: usize = 1_000_000;
    fn word(pool: &mut Vec<u8>, text: &str) -> u32 {
        let h = pool.len() as u32;
        pool.extend((text.len() as u32).to_le_bytes());
        pool.extend(text.as_bytes());
        h
    }
    fn choose<'a>(state: &mut u64, list: &[&'a str]) -> &'a str {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        list[*state as usize % list.len()]
    }
    // The driver inserts the pin's closedby_value, grabber, part_value
    // and autocomplete bodies here, verbatim.
    // INSERT_REFERENCE
    #[test]
    fn generated_inputs() {
        let mut seed = 0x214365879abcdeff;
        let mut pool = vec![0u8; 2];
        let mut out = [0u32; 32];
        let mut buf = Vec::new();
        let plan = exact_core_plan::PlanRef::new(
            contract::compile("component App:\n  view:\n    text \"Fixture\"\n").unwrap(),
        );
        let mut passed = 0usize;
        for i in 0..CASES {
            let mut pick = |v: &[&'static str]| choose(&mut seed, v);
            let kind = pick(&[
                "x-exact/",
                "x-exact/a",
                "x-exact/海",
                "x-exact/x-exact/",
                "x-exac/",
                "x-exact/b",
                "x-exact/\0",
            ]);
            let mut wire = kind.to_owned();
            for _ in 0..4 {
                wire.push('\n');
                wire.push_str(pick(&[
                    "", "-", "+", "-0", "00", "1", "100", "5", "1.79", "01", " 0", "2", "inf",
                    "NaN", "9",
                ]));
                wire.push_str(pick(&[
                    "", "", "", "1", ".5", ".", "e-324", "e+308", "e-20", "e", "E5", "e309",
                ]));
            }
            if i % 11 != 0 {
                wire.push('\n');
            }
            wire.push_str(pick(&["", "海", "\n", "\0", "\r\n", "a/%", "🦎"]));
            let event = [EventKind::Dragover, EventKind::Dragleave, EventKind::Drop][i % 3];
            let expected = local_drop(&Properties::default(), &wire, event);
            let mut result = [0u64; 11];
            let status =
                k::ce_native_local_drop(&[], 0, 0, wire.as_bytes(), (i % 3) as u32, &mut result)
                    .unwrap();
            if let Some(PlanValue::Record(fields)) = expected {
                assert_eq!(status, 0, "drop {i} {wire:?}");
                for j in [0, 1, 7, 8] {
                    assert_eq!(
                        result[j],
                        fields[j].as_number().unwrap().to_bits(),
                        "drop {i} {wire:?}"
                    );
                }
                assert_eq!(result[9] as usize, kind.len(), "drop {i} {wire:?}");
            } else {
                assert_eq!(status, 5, "drop {i} {wire:?}");
            }

            let mut data = pick(&[
                "{\"exact-gesture\":\"",
                "\"exact-gesture\":\"",
                "\"exact-gesture\": \"",
                "[[{\"exact-gesture\":\"",
            ])
            .to_owned();
            for _ in 0..i % 13 {
                data.push_str(pick(&[
                    "\\n", "\\t", "\\r", "\\/", "\\\\", "\\\"", "\\x", "\\海", "🦎", "\n", "\r\n",
                    "\0", "a", "\"", "\\",
                ]));
            }
            data.push(char::from((i % 128) as u8));
            data.push_str(pick(&[
                "",
                "\\",
                "\"",
                "\"}]]",
                "\",\"exact-gesture\":\"x\"}",
            ]));
            let expected = gesture_spec(&data);
            buf.resize(data.len(), 0);
            let n = k::ce_native_gesture_spec(data.as_bytes(), &mut buf).unwrap();
            match expected {
                None => assert_eq!(n, u32::MAX, "gesture {i} {data:?}"),
                Some(s) => {
                    assert_eq!(n as usize, s.len(), "gesture {i} {data:?}");
                    assert_eq!(&buf[..s.len()], s.as_bytes(), "gesture {i} {data:?}");
                    if !s.is_empty() {
                        assert_eq!(
                            k::ce_native_gesture_spec(data.as_bytes(), &mut buf[..s.len() - 1])
                                .unwrap(),
                            u32::MAX - 1,
                            "short {i} {data:?}"
                        );
                    }
                }
            }
            let mut autofill = String::new();
            for _ in 0..i % 7 {
                autofill.push_str(pick(&[
                    "section-a",
                    "section-",
                    "shipping",
                    "billing",
                    "WORK",
                    "home",
                    "mobile",
                    "fax",
                    "email",
                    "name",
                    "tel-national",
                    "on",
                    "OFF",
                    "tel",
                    "impp",
                    "webauthn",
                    "",
                    "🦎",
                    "cc-exp",
                ]));
                autofill.push_str(pick(&["", " ", "  ", "\t", "\n", "\r", "\x0c", "\x0b"]));
            }
            pool.truncate(2);
            let mut a = [0u32; 32];
            a[1] = 4;
            a[9] = 1;
            a[14] = word(&mut pool, &autofill);
            let status = k::ce_native_field(&a, &pool, &mut out).unwrap();
            match autocomplete(&autofill) {
                Ok((content, off)) => assert_eq!(
                    (status, out[4], out[5], out[6]),
                    (0, content.unwrap_or(0), off as u32, off as u32),
                    "field {i} {autofill:?}"
                ),
                Err(e) => assert_eq!(
                    status,
                    if e.starts_with("autocomplete ") { 6 } else { 7 },
                    "field {i} {autofill:?} {e}"
                ),
            }

            let mut key = pick(&[
                "",
                "0",
                " ",
                "+",
                "-",
                "00",
                "1844674407370955161",
                "18446744073709551615",
            ])
            .to_owned();
            for _ in 0..i % 22 {
                key.push_str(pick(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]));
            }
            key.push_str(pick(&["", "", "", "x", "\n", "\0"]));
            pool.truncate(2);
            a.fill(0);
            a[16] = word(&mut pool, &key);
            assert_eq!(
                k::ce_navigation_extract(&a, &pool, &mut out, &mut []).unwrap(),
                0,
                "key {i} {key:?}"
            );
            let parsed = (out[12] != 0).then(|| (u64::from(out[13]) << 32) | u64::from(out[14]));
            assert_eq!(parsed, key.parse::<u64>().ok(), "key {i} {key:?}");

            let close = pick(&[
                "none",
                "closerequest",
                "any",
                "NONE",
                "",
                " any",
                "any\n",
                "any",
            ]);
            let grab = pick(&["auto", "visible", "hidden", "Auto", "visible ", "", "\0"]);
            let part = pick(&["title", "message", "actions", "Title", "actions ", "", "海"]);
            let close = if i % 8 == 0 { key.as_str() } else { close };
            let grab = if i % 8 == 1 { autofill.as_str() } else { grab };
            let part = if i % 2 == 0 { data.as_str() } else { part };
            pool.truncate(2);
            a.fill(0);
            a[28] = word(&mut pool, "dialog");
            a[29] = word(&mut pool, close);
            a[30] = word(&mut pool, &key);
            a[31] = word(&mut pool, grab);
            let status = k::ce_dialog_entry(&a, &pool, 1, &mut out).unwrap();
            match (closedby_value(close), grabber(grab)) {
                (Err(_), _) => assert_eq!(status, 10, "{close:?} {grab:?}"),
                (_, None) => assert_eq!(status, 11, "{close:?} {grab:?}"),
                (Ok(c), Some(g)) => {
                    assert_eq!((status, out[26], out[27]), (0, c, g), "{close:?} {grab:?}")
                }
            }
            let mut r = [0u32; 96];
            r[32] = 10;
            r[35] = 10;
            r[36] = 1;
            r[38] = 1;
            r[39] = 1;
            r[64] = 20;
            r[67] = 20;
            r[68] = 2;
            r[85] = word(&mut pool, part);
            let mut dst = [0u32; 96];
            let code =
                k::ce_native_dialog_publish(&r, &[64], &pool, 1, &mut [0; 6], &mut dst).unwrap();
            match part_value(part) {
                Ok(v) => assert_eq!((code, dst[68]), (0, v), "part {part:?}"),
                Err(_) => assert_eq!(code, (u64::from(r[85]) << 32) | 9, "part {part:?}"),
            }
            let mut title = String::new();
            for _ in 0..i % 15 {
                title.push_str(pick(&[
                    " ", "\n", "\r", "\t", "\0", "海", "\u{61c}", "\u{61d}", "\u{200b}",
                    "\u{200f}", "\u{202e}", "\u{2066}", "a", ":",
                ]));
            }
            let raw = seed;
            transfer_case(i, &wire, kind, event, &title, raw, &plan);
            if i % 3 == 0 {
                let valid = format!("x-exact/a\n1\n-0\n3\n4\n{title}");
                transfer_case(
                    i + 1,
                    &valid,
                    "x-exact/a",
                    EventKind::Drop,
                    &title,
                    raw,
                    &plan,
                );
            }
            scalar_case(i, raw, &title, &key, &data);
            field_case(i, &autofill);
            passed += 1;
        }
        eprintln!("native generated {passed} each");
    }

    #[test]
    fn removed_child_reference() {
        let mut nav = Navigation::default();
        for (node, children) in [(10, vec![99]), (99, vec![])] {
            nav.apply(
                node,
                NavUpdate {
                    facts: 0,
                    children: Some(children),
                    name: None,
                    scrolls: false,
                    disabled: false,
                    symbol: None,
                    route: None,
                },
            );
        }
        nav.remove(99);
        let mut sides = Sides::default();
        nav.publish(
            &ReaderProjection::default(),
            &NodeNumbers::default(),
            &mut sides,
            &BTreeSet::new(),
        )
        .unwrap();
        assert!(sides.chrome.is_empty() && sides.chrome_items.is_empty());
        let mut rows = [0; 64];
        rows[32] = 10;
        rows[38] = 1;
        let mut children = [99];
        assert_eq!(k::ce_native_resolve_edges(&rows, &mut children).unwrap(), 0);
        assert_eq!(children, [0]);
    }

    #[test]
    fn long_parts() {
        for n in [65535, 65536, 65537, 100000, 1000000] {
            let zeroes = "0".repeat(n);
            let wire = format!("x-exact/a\n1{zeroes}e-{n}\n0\n1\n2\n");
            let expected = local_drop(&Properties::default(), &wire, EventKind::Dragover);
            let mut row = [0; 11];
            let code = k::ce_native_local_drop(&[], 0, 0, wire.as_bytes(), 0, &mut row).unwrap();
            if let Some(PlanValue::Record(fields)) = expected {
                assert_eq!(code, 0, "{n} zeros");
                assert_eq!(
                    row[7],
                    fields[7].as_number().unwrap().to_bits(),
                    "{n} zeros"
                );
            } else {
                assert_eq!(code, 5, "{n} zeros");
            }
            let data = format!(r#""exact-gesture":"{zeroes}""#);
            let mut out = vec![0; n];
            assert_eq!(
                k::ce_native_gesture_spec(data.as_bytes(), &mut out).unwrap() as usize,
                n
            );
            assert_eq!(out, gesture_spec(&data).unwrap().into_bytes());
        }
    }

    #[test]
    fn gradient_and_bytes() {
        for v in 0..=255u8 {
            let bytes = [v];
            let valid = std::str::from_utf8(&bytes).is_ok();
            let mut row = [0; 32];
            row[16] = 2;
            assert_eq!(
                k::ce_navigation_extract(&row, &[0, 0, 1, 0, 0, 0, v], &mut [0; 32], &mut [])
                    .unwrap(),
                if valid { 0 } else { 2 }
            );
            assert_eq!(
                k::ce_native_local_drop(&[], 0, 0, &bytes, 0, &mut [0; 11]).unwrap(),
                if valid { 5 } else { 2 }
            );
            assert_eq!(
                k::ce_native_gesture_spec(&bytes, &mut [0; 1]).unwrap(),
                u32::MAX
            );
        }
        for w in [
            0.,
            -0.,
            f32::from_bits(1),
            f32::from_bits(3),
            f32::from_bits(5),
            f32::from_bits(0x800001),
            16777216.,
            3e38,
            f32::MAX,
        ] {
            for h in [0., 1., w] {
                for corner in [false, true] {
                    let [(a, b), (c, d)] = exact_schema::gradient::line([w, h], [1., -1.], corner);
                    let mut dst = [0.; 4];
                    assert!(k::sc_line(w, h, 1., -1., corner, &mut dst).unwrap());
                    for (x, y) in [a, b, c, d].into_iter().zip(dst) {
                        assert!(
                            (x.is_nan() && y.is_nan()) || x.to_bits() == y.to_bits(),
                            "{w} {h} {corner} {x} {y}"
                        );
                    }
                }
            }
        }
    }
}
