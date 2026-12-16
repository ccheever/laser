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
        let markers = ["", tag, sep];
        let value = ffi::at_world_audit(obj.as_bytes(), &packed, &frame(markers), &mut d).unwrap();
        check(
            &obj,
            value,
            &d,
            audit::audit_object_bytes(obj.as_bytes(), &spans, &markers),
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
        doc.insert_str(1, ["", "\r", "\r\n", "\n\r"][(v >> 24) % 4]);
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
        generated_parsers(index, v, &mut events, &mut text, &mut d);
        count += 1;
    }
    println!("GENERATED {count}");
}

// Reuse the pinned Rust policy bodies with an in-memory Cargo.toml.
// The fixed harvest also exercises the actual filesystem calls.
mod metadata {
    use super::{audit::WorldRendererPolicy, Path, Result};
    pub mod fs {
        use std::cell::RefCell;
        thread_local! {pub static INPUT: RefCell<String> = RefCell::default();}
        pub fn read_to_string(path: &std::path::Path) -> std::io::Result<String> {
            assert_eq!(path, std::path::Path::new("virtual/Cargo.toml"));
            Ok(INPUT.with(|s| s.borrow().clone()))
        }
    }
    include!("metadata.rs");
}

fn artifact(output: std::process::Output) -> Result<PathBuf> {
    include!("artifact.rs")
}

fn generated_parsers(index: u32, v: usize, events: &mut [u32], text: &mut [u8], d: &mut [u8]) {
    let example = [
        "",
        "example=[{name='bake_shaders'}]\n",
        "[[example]]\nname='other'\n",
        "[[example]]\nname='bake_shaders'\n",
        "example = [{name='other'}, {name='bake_shaders'}]\n",
        "example = false\n",
        "example = [\n",
        "example = [1]\r\n",
    ][(v >> 2) % 8];
    let dep = [
        "",
        "[dependencies]\nexact-game-hosted='1'\n",
        "[dependencies.exact-game-render-core]\npath='x'\n",
        "[dependencies]\nother='1'\n",
    ][(v >> 5) % 4];
    let renderer = [
        "",
        "renderer='baked'\n",
        "renderer='none'\n",
        "renderer='bad'\n",
        "renderer=0\n",
        "renderer=\"\\u006eone\"\n",
        "renderer=true\n",
        "renderer='😀'\n",
    ][(v >> 8) % 8];
    let assets = [
        "",
        "assets=true",
        "assets=false",
        "assets='true'",
        "assets=1",
        "assets=[false]",
        "assets={x=1}",
        "assets=\x01",
    ][(v >> 12) % 8];
    let doc =
        format!("# {index}\n{example}{dep}[package.metadata.exact.world]\n{renderer}{assets}");
    metadata::fs::INPUT.with(|s| s.borrow_mut().clone_from(&doc));
    for want_assets in [false, true] {
        let got = ffi::at_world_renderer(
            doc.as_bytes(),
            b"pkg",
            b"virtual/Cargo.toml",
            false,
            want_assets,
            false,
            events,
            text,
            d,
        )
        .unwrap();
        let dir = Path::new("virtual");
        let want = if want_assets {
            metadata::world_requires_assets(dir, "pkg").map(|v| v as u8)
        } else {
            metadata::resolve_renderer_policy(dir, "pkg").map(|v| v as u8)
        };
        check(&doc, got, d, want, |v| vec![v]);
    }

    use std::os::unix::process::ExitStatusExt;
    let reason = ["compiler-artifact", "compiler-message"][(v >> 16) % 2];
    let name = ["exact_apple_world_table", "other"][(v >> 17) % 2];
    let file = [
        "a.a",
        "b.a/",
        "dir/.a",
        "x.a.b",
        "x.a.a",
        "a",
        "x.a//",
        "dir/../x.a",
    ][(v >> 18) % 8];
    let end = ["", "\n", "\r\n", " garbage"][(v >> 21) % 4];
    let log = format!("bad{index}\r\n{{\"reason\":\"{reason}\",\"target\":{{\"name\":\"{name}\"}},\"filenames\":[null,\"{file}\",\"last.a\"]}}{end}");
    let output = std::process::Output {
        status: std::process::ExitStatus::from_raw(0),
        stdout: log.as_bytes().to_vec(),
        stderr: vec![],
    };
    let got = ffi::at_world_artifact(log.as_bytes(), events, text, d).unwrap();
    check(&log, got, d, artifact(output), |v| {
        v.into_os_string().into_encoded_bytes()
    });
}
