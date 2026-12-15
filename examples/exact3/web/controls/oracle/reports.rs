fn main() {
    #[cfg(compare)]
    {
        compare();
        return;
    }
    let names = [
        "cancel",
        "composition",
        "early",
        "hold",
        "offer",
        "readonly",
        "settle",
        "unread",
        "writer",
    ];
    let input = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let rules: &'static serde_json::Value =
        Box::leak(Box::new(serde_json::from_str(&input).unwrap()));
    let mut rng = 1172u32;
    for i in 0..70 {
        let code = i % 35;
        let mut report = Needs::default();
        let mut rows = vec![code, 0, 0, 0, 0, 0];
        let mut text = String::new();
        if code != 0 {
            let r = &rules[((code - 1) % 17) as usize];
            let absent = code > 17;
            report.early_input = Some(admission::Decision {
                class: r["class"].as_str().unwrap(),
                clause: if absent {
                    Some(WRITER_ABSENT)
                } else {
                    r["clause"].as_str()
                },
                awaited: (absent || r["awaited"] == true).then_some(AWAITED),
            });
        }
        if i >= 35 {
            let file = "a/漢🙂.rs";
            rows[1..].copy_from_slice(&[file.len() as u32 + 1, 0, 42, 12, 4]);
            text.push_str(file);
            report.early_input_source = Some(exact_diag::Range {
                file: file.into(),
                start: 0,
                end: 42,
                line: 12,
                column: 4,
            });
        }
        for site in 0..(i % 5) {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let mask = if i == 1 { 511 } else { 1 + rng % 511 };
            let parts = names
                .into_iter()
                .enumerate()
                .filter_map(|(j, name)| (mask & (1 << j) != 0).then_some(name))
                .collect::<Vec<_>>();
            let tag = (rng & 1 != 0).then(|| "input".to_owned());
            let test_id = (rng & 2 != 0).then(|| "a\n\u{0011}\"\\\t💡".to_owned());
            let source = (rng & 4 != 0).then(|| {
                if rng & 8 == 0 {
                    "".into()
                } else {
                    "app:1".into()
                }
            });
            rows.extend([site * 2, mask]);
            for value in [&tag, &test_id, &source] {
                rows.push(value.as_ref().map_or(0, |v| v.len() as u32 + 1));
                if let Some(v) = value {
                    text.push_str(v);
                }
            }
            report.controls.push((site as usize * 2, parts.clone()));
            report.union.extend(parts.iter().copied());
            report.control_sources.push(ControlSource {
                site: site as usize * 2,
                parts,
                source,
                test_id,
                tag,
            });
        }
        println!(
            "{}",
            serde_json::json!([rows, text, serde_json::to_string(&report).unwrap()])
        );
    }
}

#[cfg(compare)]
mod bindings {
    include!(env!("BINDINGS"));
}
#[cfg(compare)]
fn compare() {
    let mut seed = 1172u64;
    let mut out = [0; 4096];
    let mut invalid = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut raw = Vec::from("file🙂\n\0\"".as_bytes());
        match i % 5 {
            0 => raw.extend_from_slice(&seed.to_le_bytes()),
            1 => raw.push((i / 5) as u8),
            2 => raw.truncate(i % 12),
            3 => raw.extend_from_slice(seed.to_string().as_bytes()),
            _ => raw.clear(),
        }
        let len = raw.len() as u32 + 1;
        let mut rows = [0, 0, 0, 0, 0, 0, seed as u32, 32, 0, 0, 0];
        let field = i % 4;
        rows[[1, 8, 9, 10][field]] = len;
        // Include malformed escapes, invalid UTF-8, framing errors, and
        // nested containers. Only unsigned counts occur in reports.
        let mut doc =
            serde_json::to_vec(&serde_json::json!([{"n":seed,"s":String::from_utf8_lossy(&raw)}]))
                .unwrap();
        match i % 7 {
            0 => doc.pop().map(|_| ()).unwrap(),
            1 => {
                doc.extend_from_slice(&raw);
            }
            2 => {
                doc[1] = 255;
            }
            3 => {
                doc = vec![34, 92, (i / 7) as u8, 34];
            }
            4 => {
                doc = vec![34, (i / 7) as u8, 34];
            }
            5 => {
                doc.extend_from_slice(b"\n  ");
            }
            _ => {}
        }
        let reference = serde_json::from_slice::<serde_json::Value>(&doc).ok();
        assert_eq!(host_value(&doc), reference, "token {i}: {doc:?}");
        let Ok(s) = String::from_utf8(raw.clone()) else {
            invalid += 1;
            assert_eq!(
                bindings::ffi::web_control_json(&rows, &raw, &mut out).unwrap(),
                -2,
                "{i} {raw:?}"
            );
            continue;
        };
        let mut report = Needs::default();
        let parts = vec!["readonly"];
        report.union.insert("readonly");
        let site = rows[6] as usize;
        report.controls.push((site, parts.clone()));
        let mut source = ControlSource {
            parts,
            site,
            ..ControlSource::default()
        };
        match field {
            0 => {
                report.early_input_source = Some(exact_diag::Range {
                    file: s,
                    start: 0,
                    end: 0,
                    line: 0,
                    column: 0,
                })
            }
            1 => source.tag = Some(s),
            2 => source.test_id = Some(s),
            _ => source.source = Some(s),
        }
        report.control_sources.push(source);
        let want = serde_json::to_vec(&report).unwrap();
        let cap = if i % 7 == 0 {
            (seed as usize) % want.len()
        } else {
            want.len()
        };
        let n = bindings::ffi::web_control_json(&rows, &raw, &mut out[..cap]).unwrap();
        assert_eq!(
            n,
            if cap < want.len() { -1 } else { cap as i64 },
            "{i} {raw:?}"
        );
        if n >= 0 {
            assert_eq!(want, out[..cap], "{i} {raw:?}");
            assert_eq!(
                host_value(&out[..cap]).unwrap(),
                serde_json::to_value(&report).unwrap(),
                "{i} {raw:?}"
            );
        }
    }
    println!("{{\"inputs\":1000000,\"token_inputs\":1000000,\"invalid_utf8\":{invalid}}}");
}
