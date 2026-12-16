use policy::{ChunkCapabilities, DocumentCspPolicy, ImportMap};
use std::collections::BTreeMap;

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn refusal_order() {
    // Capture panic versus normal return, including errors in earlier rows.
    let docs = ["early".to_string(), "later".to_string()];
    let files = BTreeMap::from([(docs[0].clone(), b"<!--".to_vec())]);
    for (keys, range) in [
        (&docs[..], None),
        (&docs[1..], None),
        (&docs[..1], Some(5..5)),
        (&docs[..1], Some(0..5)),
        (&docs[..1], Some(4..5)),
    ] {
        let mut map = ImportMap::new();
        if let Some(r) = range {
            map.insert(docs[0].clone(), (r, policy::inline_digest(b"")));
        }
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let expected = std::panic::catch_unwind(|| policy::policies(keys, &files, &map, false, false));
        let actual = std::panic::catch_unwind(|| adapted::policies(keys, &files, &map, false, false));
        std::panic::set_hook(hook);
        assert!(chunks::took("web_policies"));
        assert_eq!(actual.ok(), expected.ok(), "{keys:?} {files:?} {map:?}");
    }
}

fn main() {
    refusal_order();
    let mut seed = 0x9c0b9e11;
    let docs = vec!["page".to_string()];
    let mut count = 0;
    for i in 0..1_000_000 {
        let v = next(&mut seed);
        let b = (v >> 24) as u8;
        let scalar = char::from(b);
        let caps = ChunkCapabilities {
            links_wasm: v & 1 != 0,
            links_verified_workers: v & 2 != 0,
        };
        let proto = ["https://", "http://", "ws://", "wss://", "ftp://", ""][(v as usize >> 5) % 6];
        let tail =
            ["", "/", "?abc", "..x", ":65536", ":65535", ":", ":0", "-z"][(v as usize >> 9) % 9];
        let origin = format!("{proto}x{}.{}{scalar}{tail}", v % 999, i);
        let input = v.to_le_bytes();
        let data = [input.as_slice(), origin.as_bytes()].concat();
        let digest = policy::inline_digest(&data);
        assert_eq!(adapted::inline_digest(&data), digest, "input {i} {data:?}");
        assert!(chunks::took("web_inline_digest"), "skipped K inline_digest on case {i}");
        assert_eq!(
            adapted::digest(&data),
            policy::digest(&data),
            "input {i} {data:?}"
        );
        assert!(chunks::took("web_digest"), "skipped K digest on case {i}");
        let mut bad = digest.clone();
        let at = (v % 44) as usize;
        bad.replace_range(at..at + 1, &scalar.to_string());
        let hashes = [digest.as_str(), bad.as_str()];
        let h = &hashes[..((v >> 3) % 3) as usize];
        let origins = [origin.as_str(), origin.as_str()];
        let p = DocumentCspPolicy {
            allow_self_scripts: v & 8 != 0,
            inline_script_digests: h,
            inline_style_digests: &hashes[..1],
            frame_origins: &origins,
            caps,
        };
        assert_eq!(
            adapted::build_document_csp(h, caps),
            policy::build_document_csp(h, caps),
            "{i} {p:?}"
        );
        assert!(chunks::took("web_build_document_csp"), "skipped K build_document_csp on case {i}");
        assert_eq!(
            adapted::build_document_csp_with_connect(h, caps, &origins),
            policy::build_document_csp_with_connect(h, caps, &origins),
            "{i} {p:?}"
        );
        assert!(chunks::took("web_build_document_csp_with_connect"), "skipped K build_document_csp_with_connect on case {i}");
        assert_eq!(
            adapted::build_document_csp_v2(&p),
            policy::build_document_csp_v2(&p),
            "{i} {p:?}"
        );
        assert!(chunks::took("web_build_document_csp_v2"), "skipped K build_document_csp_v2 on case {i}");
        let raw = [
            "style", "script", "xmp", "p", "title", "textarea", "IFRAME", "noscript", "noembed",
            "A",
        ][(v as usize >> 10) % 10];
        let attr = [
            "",
            " src",
            " type=module",
            " type='importmap'",
            "\ntype=application/json",
            "\u{3000}TYPE=text/javascript",
            " title='>'",
            " type",
        ][(v as usize >> 14) % 8];
        let prefix = ["", "<!--", "<!---->", "&<", "<script></script>"][(v as usize >> 19) % 5];
        let suffix =
            ["", ">", "</script>", "-->", "<script type=module>", "</x/>"][(v as usize >> 22) % 6];
        let html =
            format!("{prefix}<{raw}{attr}>{scalar}{i}<script>{scalar}\n</script></{raw}>{suffix}");
        assert_eq!(
            adapted::inline_scripts(&html),
            policy::inline_scripts(&html),
            "{i} {html:?}"
        );
        assert!(chunks::took("web_inline_scripts"), "skipped K inline_scripts on case {i}");
        let mut bytes = html.into_bytes();
        let mut map = ImportMap::new();
        let at = v as usize % bytes.len();
        if v & 16 != 0 {
            bytes[at] = b;
        }
        if v & 32 != 0 {
            let end = if v & 64 == 0 { at + 1 } else { (v as usize >> 12) % (bytes.len()+1) };
            let hash = if v & 128 == 0 { bad } else { digest };
            map.insert(docs[0].clone(), (at..end, hash));
        }
        let files = BTreeMap::from([(docs[0].clone(), bytes)]);
        assert_eq!(
            adapted::policies(&docs, &files, &map, v & 1 != 0, v & 2 != 0),
            policy::policies(&docs, &files, &map, v & 1 != 0, v & 2 != 0),
            "{i} {files:?} {map:?}"
        );
        assert!(chunks::took("web_policies"), "skipped K policies on case {i}");
        count += 1;
    }
    println!("{count}");
}
