use std::collections::BTreeMap;

macro_rules! compare {
    ($candidate:ident) => {{
        let spans = [reference::FunctionSpan {
            nested: true,
            bytes: 4096,
        }];
        let html = "<script>live()</script>";
        let docs = ["x".to_string()];
        let files = BTreeMap::from([(docs[0].clone(), html.as_bytes().to_vec())]);
        let map = policy::ImportMap::new();
        let hash = reference::inline_digest(html.as_bytes());
        let h = [hash.as_str()];
        let caps = policy::ChunkCapabilities::default();
        let origins = ["https://example.test"];
        let p = policy::DocumentCspPolicy::default();
        [
            $candidate::check_chunk_ratchets(4, &spans)
                == reference::check_chunk_ratchets(4, &spans),
            $candidate::digest(b"abc") == reference::digest(b"abc"),
            $candidate::inline_digest(b"abc") == reference::inline_digest(b"abc"),
            $candidate::inline_scripts(html) == policy::inline_scripts(html),
            $candidate::policies(&docs, &files, &map, true, true)
                == policy::policies(&docs, &files, &map, true, true),
            $candidate::build_document_csp(&h, caps) == policy::build_document_csp(&h, caps),
            $candidate::build_document_csp_with_connect(&h, caps, &origins)
                == policy::build_document_csp_with_connect(&h, caps, &origins),
            $candidate::build_document_csp_v2(&p) == policy::build_document_csp_v2(&p),
        ]
    }};
}
fn main() {
    let compared = compare!(adapted);
    let bypass = compare!(skipped);
    assert!(compared.iter().all(|n| *n), "{compared:?}");
    assert!(bypass.iter().all(|n| !*n), "{bypass:?}");
    let mut seed = 0x4ab79a0b_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as usize
    };
    let mut done = 0;
    for i in 0..1_000_000 {
        let spans = (0..next() % 13).map(|_| {
            let v = next();
            let bytes = match v % 16 {
                0 => usize::MAX,
                1 => 4096,
                2 => 4095,
                3 => 0,
                _ => v % 4200,
            };
            reference::FunctionSpan { nested: v & 256 != 0, bytes }
        }).collect::<Vec<_>>();
        let chunk = match i % 16 {
            0 => usize::MAX,
            1 => 0,
            _ => next() % 10000,
        };
        assert_eq!(
            adapted::check_chunk_ratchets(chunk, &spans),
            reference::check_chunk_ratchets(chunk, &spans),
            "case {i} chunk {chunk} spans {spans:?}"
        );
        done += 1;
    }
    println!("{} {done}", compared.len());
}
