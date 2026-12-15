// The same test is compiled into the reference and adapted publication.
// Compare all output bytes, including explicit error and record boundaries.
#[test]
fn web_active_reply_cases() {
    use crate::live_replies::{content, emit, Replies};
    use exact_plan::Code;
    use std::io::{BufWriter, Write};
    let mut file =
        BufWriter::new(std::fs::File::create(std::env::var_os("REPLY_OUTPUT").unwrap()).unwrap());
    let temp = tempfile::tempdir().unwrap();
    let app = temp.path().join("app.contract");
    std::fs::write(
        &app,
        include_str!("../tests/fixtures/live-replies/app.contract"),
    )
    .unwrap();
    let template: serde_json::Value =
        serde_json::from_str(include_str!("../tests/fixtures/live-replies/app.json")).unwrap();
    let (mut accepted, mut refused) = (0, 0);
    for seed in 0..48 {
        let mut manifest = template.clone();
        let spec = &mut manifest["event_streams"]["event"];
        spec["idle_ms"] = serde_json::json!([101, 100, 3000, 3600000, 3599999, 800][seed % 6]);
        if seed & 1 == 0 {
            spec.as_object_mut().unwrap().remove("on_open");
        }
        if seed & 2 == 0 {
            spec.as_object_mut().unwrap().remove("on_end");
        }
        if seed & 4 != 0 {
            spec["on_event"] = serde_json::json!("reconnect");
        }
        if seed % 7 == 0 {
            spec.as_object_mut().unwrap().remove("idle_ms");
        }
        if seed % 11 == 0 {
            manifest.as_object_mut().unwrap().remove("event_streams");
        }
        std::fs::write(temp.path().join("app.json"), manifest.to_string()).unwrap();
        let (compiled, map) = contract::compile_path_mapped_with_omissions(&app, false).unwrap();
        let mut plan = crate::plan::Plan::new(&compiled);
        match seed % 4 {
            0 => {
                manifest
                    .as_object_mut()
                    .unwrap()
                    .remove("web_live_markdown");
            }
            1 => manifest["web_live_markdown"] = serde_json::json!(false),
            2 => manifest["web_live_markdown"] = serde_json::json!(183),
            _ => {}
        }
        let result = Replies::read(&manifest, &plan, &map);
        match result {
            Err(e) => {
                refused += 1;
                writeln!(file, "{seed} {e:?}").unwrap();
            }
            Ok(mut r) => {
                accepted += 1;
                let callbacks = r.actions().map(|a| a.0).collect::<Vec<_>>();
                plan.facts.replies.clone_from(&r);
                let mut js = String::new();
                let mut census = crate::census::Census::default();
                emit(&plan, &mut census, &mut js);
                writeln!(
                    file,
                    "{seed} {} {} {callbacks:?} {js:?} {}",
                    r.live,
                    r.enabled(),
                    census.refusals.len()
                )
                .unwrap();
                for launch in [true, false] {
                    for t in ["", "/*request.send*/", "/*request.send*//*request.send*/"] {
                        writeln!(file, "{:?}", r.transport(t.into(), launch)).unwrap();
                    }
                }
                r.select_reader(17, Code { offset: 12, len: 3 });
                plan.facts.replies.clone_from(&r);
                r.select_reader(18, Code { offset: 12, len: 4 });
                for site in [17, 18] {
                    writeln!(
                        file,
                        "{} {}",
                        content(&plan, site, "body".into()),
                        r.sites.contains(&site)
                    )
                    .unwrap();
                }
            }
        }
    }
    assert!(accepted > 0 && refused > 0);
    std::fs::write(
        std::env::var_os("REPLY_COUNTS").unwrap(),
        format!("{accepted} {refused}"),
    )
    .unwrap();
    let mut r = Replies::default();
    let mut seed = 0x9ec3ac3du32;
    for i in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        if i % 128 == 0 {
            r = Replies::default();
        }
        let site = if i % 97 == 0 {
            usize::MAX
        } else {
            (seed % 61) as usize
        };
        let text = Code {
            offset: seed & 511,
            len: (seed >> 8) % 31,
        };
        if i % 3 == 1 {
            r.select_reader(site, text);
        }
        let read = r.reads_live_markdown(&[Code { offset: 0, len: 0 }, text]);
        let selected = r.sites.contains(&site);
        let hook = "if(row.text!==undefined){";
        let raw = format!("λ{seed}{}", hook.repeat((seed % 3) as usize));
        let result = r.patch(raw);
        let mut flags = (selected as u8) | ((read as u8) << 1) | ((r.enabled() as u8) << 2);
        let bytes = match result {
            Ok(v) => v,
            Err(e) => {
                flags |= 8;
                e
            }
        };
        file.write_all(&[flags]).unwrap();
        file.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
        file.write_all(bytes.as_bytes()).unwrap();
    }
    file.flush().unwrap();
}
