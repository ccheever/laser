// Native probes use the same statically linked K bodies as Cargo.
use super::*;
use std::collections::BTreeSet;
fn check<T>(case: &str, n: i64, buf: &[u8], r: Result<T>, render: impl FnOnce(T) -> Vec<u8>) {
    let (answer, bad) = match r {
        Ok(value) => (render(value), false),
        Err(e) => (e.to_string().into_bytes(), true),
    };
    assert_eq!(
        (n, &buf[..answer.len()]),
        (answer.len() as i64 + ((bad as i64) << 32), &answer[..]),
        "input {case:?}"
    );
}
#[test]
fn generated_worlds() {
    let mut seed = 0x5e1ec7u32;
    let mut d = [0; 4096];
    let mut events = [0; 4096];
    let mut text = [0; 1024];
    let expected = BTreeSet::from([
        "_exact_world_close".to_owned(),
        "_exact_world_mount".to_owned(),
    ]);
    let keys = frame(&expected);
    let choices = [
        "",
        "naga::",
        "dev_driver",
        "agent_driver",
        "4naga",
        "11development",
        "libnaga",
        "exact_game_core::development::reserved",
        "00000000 t",
        "T",
        "t ",
        "F",
        "t\u{200a}",
        "exact_session::test_driver",
        "_development::",
        "foo.o:",
    ];
    let mut count = 0u32;
    for index in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let v = seed as usize;
        let tag = choices[v % choices.len()];
        let sep = [" ", "\t", "\n", "\r\n", "\u{a0}", "", ":", "\u{b}"][(v >> 4) % 8];
        let sym = format!("{tag}{sep}{} {:x}{}", choices[(v >> 7) % 16], v, sep);
        let value = ffi::at_world_symbols(sym.as_bytes(), &mut d).unwrap();
        check(&sym, value, &d, audit::audit_archive_symbols(&sym), |x| {
            x.to_string().into_bytes()
        });
        let value = ffi::at_world_verify(sym.as_bytes(), &keys, &mut d).unwrap();
        check(
            &sym,
            value,
            &d,
            audit::verify_isolated_exports(&sym, &expected),
            |_| vec![],
        );
        let prefix = ["", "//", "/*", "ident_", "\n", "/*a*/", "//xy\n", "1"][(v >> 11) % 8];
        let suffix = ["", "()", "*/", "_", "(", " (", "\u{a0}()", "/**/()"][(v >> 14) % 8];
        let hdr = format!(
            "exact_world_mount(); {prefix}exact_world_{index}{suffix}\nexact_world_close();"
        );
        let value = ffi::at_world_exports(hdr.as_bytes(), &mut d).unwrap();
        check(&hdr, value, &d, audit::expected_world_exports(&hdr), |v| {
            frame(&v)
        });
        let obj = format!("{tag}@vertex{index}{sep}{tag}{tag}");
        let parts = [tag.as_bytes().to_vec(), sep.as_bytes().to_vec()];
        let spans = audit::find_embedded_ranges(obj.as_bytes(), &parts);
        let packed: Vec<_> = spans
            .iter()
            .flat_map(|p| [p.start as u32, p.end as u32])
            .flat_map(u32::to_le_bytes)
            .collect();
        let value = ffi::at_world_ranges(obj.as_bytes(), &frame(&parts), &mut d).unwrap();
        assert_eq!(
            (value, &d[..packed.len()]),
            (packed.len() as i64, packed.as_slice()),
            "{obj:?}"
        );
        let value = ffi::at_world_audit(obj.as_bytes(), &packed, &frame([tag]), &mut d).unwrap();
        check(
            &obj,
            value,
            &d,
            audit::audit_object_bytes(obj.as_bytes(), &spans, &[tag]),
            |_| vec![],
        );
        let flags = audit::merged_encoded_rustflags(None, Some(&sym), &[tag, sep]);
        let value = ffi::at_world_flags(b"", sym.as_bytes(), &frame([tag, sep]), &mut d).unwrap();
        assert_eq!(
            (value, &d[..flags.len()]),
            (flags.len() as i64, flags.as_bytes()),
            "{sym:?}"
        );
        let atom = [
            "null",
            "{}",
            "0",
            "true",
            "[\"a\"]",
            "\"a\"",
            "\"\\u0041\"",
            "\"😀\"",
            "[null]",
            "false",
            "1e400",
            "-0",
            "\"\\uDC00\"",
            "\"\\uD800\"",
            "\"\\t\"",
            "[1,]",
        ][(v >> 18) % 16];
        let key = ["a", "\\u0061", "\\n", "😀"][(v >> 22) % 4];
        let mut doc = format!(
            r#"{{"worlds":{{"a":"p","n{index}":"{tag}","{key}":{atom}}},"apple":{{"twoFingerWorlds":{atom}}}}}"#
        );
        if v % 13 == 0 {
            doc.pop();
        }
        let value = ffi::at_world_manifest(doc.as_bytes(), &mut events, &mut text, &mut d).unwrap();
        let parsed = serde_json::from_str::<Value>(&doc);
        check(&doc, value, &d, parsed.map_err(Into::into), |v| {
            frame(
                v["worlds"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .filter_map(|(k, v)| v.as_str().map(|p| (k.as_str(), p)))
                    .collect::<BTreeMap<_, _>>()
                    .into_iter()
                    .flat_map(|(k, p)| [k, p]),
            )
        });
        let value = ffi::at_world_contacts(
            doc.as_bytes(),
            &frame(["a"]),
            &mut events,
            &mut text,
            &mut d,
        )
        .unwrap();
        let r: Result<_> = serde_json::from_str(&doc)
            .map_err(Into::into)
            .and_then(|v| {
                subject::contact_surfaces(&v, &BTreeMap::from([("a".into(), "p".into())]))
            });
        check(&doc, value, &d, r, frame);
        count += 1;
    }
    println!("GENERATED {count}");
}
