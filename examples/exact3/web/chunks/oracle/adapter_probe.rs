use std::collections::BTreeMap;

macro_rules! compare {
    ($candidate:ident) => {{
        let session = "function s(){let π=1}";
        let templates = BTreeMap::from([("a".to_string(),"()=>π++".to_string())]);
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
        macro_rules! probe {
            ($entry:ident, $same:expr) => {
                ($same, chunks::took(stringify!($entry)))
            };
        }
        [
            probe!(web_chunks_resolve, $candidate::session_names(session)==reference::session_names(session)),
            probe!(web_chunks_resolve, $candidate::close_templates(&templates,session)==reference::close_templates(&templates,session)),
            probe!(web_chunks_resolve, $candidate::missing_session_helpers("π()", &["π"])==reference::missing_session_helpers("π()", &["π"])),
            probe!(web_chunks_resolve, $candidate::session_names("function f(){")==reference::session_names("function f(){")),
            probe!(web_check_chunk_ratchets, $candidate::check_chunk_ratchets(4, &spans)
                == reference::check_chunk_ratchets(4, &spans)),
            probe!(web_digest, $candidate::digest(b"abc") == reference::digest(b"abc")),
            probe!(web_inline_digest, $candidate::inline_digest(b"abc") == reference::inline_digest(b"abc")),
            probe!(web_inline_scripts, $candidate::inline_scripts(html) == policy::inline_scripts(html)),
            probe!(web_policies, $candidate::policies(&docs, &files, &map, true, true)
                == policy::policies(&docs, &files, &map, true, true)),
            probe!(web_build_document_csp, $candidate::build_document_csp(&h, caps) == policy::build_document_csp(&h, caps)),
            probe!(web_build_document_csp_with_connect, $candidate::build_document_csp_with_connect(&h, caps, &origins)
                == policy::build_document_csp_with_connect(&h, caps, &origins)),
            probe!(web_build_document_csp_v2, $candidate::build_document_csp_v2(&p) == policy::build_document_csp_v2(&p)),
        ]
    }};
}
fn main() {
    let max = u32::MAX as usize;
    assert_eq!(adapted::next_capacity(max/2), Some(max-1));
    assert_eq!(adapted::next_capacity(max/2+1), Some(max));
    assert_eq!(adapted::next_capacity(max-1), Some(max));
    assert_eq!(adapted::next_capacity(max), None);
    let compared = compare!(adapted);
    let bypass = compare!(skipped);
    let rust = compare!(forwarded);
    chunks::inject_fault(true);
    let corrupted = compare!(adapted);
    let discarded = compare!(discarded);
    chunks::inject_fault(false);
    // Discarding K's answer conceals every injected fault. The check
    // requires an observable difference on each such call.
    assert!(discarded.iter().all(|v| *v == (true, true)), "{discarded:?}");
    assert!(compared.iter().all(|v| *v == (true, true)), "{compared:?}");
    assert!(bypass.iter().all(|v| *v == (false, false)), "{bypass:?}");
    assert!(rust.iter().all(|v| *v == (true, false)), "{rust:?}");
    assert!(corrupted.iter().all(|v| *v == (false, true)), "{corrupted:?}");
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
        assert!(chunks::took("web_check_chunk_ratchets"), "skipped K on case {i}");
        done += 1;
    }
    println!("{} {} {} {} {done}", bypass.len(), rust.len(), corrupted.len(), discarded.len());
}
