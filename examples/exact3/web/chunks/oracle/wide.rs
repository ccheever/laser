use policy::{ChunkCapabilities, ImportMap};
use std::collections::BTreeMap;

fn main() {
    // The skipped map occupies virtual address space only. The suffix has
    // a real script past 2^32. No multi-gigabyte file or resident copy.
    let boundary = u32::MAX as usize + 1;
    let suffix = b"<script>after</script>";
    let docs = ["x".to_string()];
    let mut html = vec![0; boundary + suffix.len()];
    html[boundary..].copy_from_slice(suffix);
    let files = BTreeMap::from([(docs[0].clone(), html)]);
    let digest = policy::inline_digest(b"shared");
    let map = ImportMap::from([(docs[0].clone(), (0..boundary, digest.clone()))]);
    let expected = policy::policies(&docs, &files, &map, true, true);
    let actual = adapted::policies(&docs, &files, &map, true, true);
    assert!(chunks::took("web_chunks_header"));
    drop(files);
    // One invalid origin exceeds the ABI in isolation. Rust rejects
    // its first byte, without allocating a large output or reading it all.
    let origin = String::from_utf8(vec![0; boundary]).unwrap();
    let caps = ChunkCapabilities::default();
    let wanted = policy::build_document_csp_with_connect(&[&digest], caps, &[&origin]);
    let got = std::panic::catch_unwind(|| {
        adapted::build_document_csp_with_connect(&[&digest], caps, &[&origin])
    });
    eprintln!(
        "single origin agrees: {}",
        got.as_ref().ok() == Some(&wanted)
    );
    assert_eq!(expected, actual);
    assert_eq!(wanted, got.unwrap());
    assert!(chunks::took("web_chunks_header"));
    println!(
        "{}",
        serde_json::json!({"document_bytes":boundary+suffix.len(),"origin_bytes":origin.len()})
    );
}
