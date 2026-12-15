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
    println!("{}", compared.len());
}
