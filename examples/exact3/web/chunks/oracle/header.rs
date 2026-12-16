fn main() {
    let digest = policy::inline_digest(b"test");
    let hashes = vec![digest.as_str(); 4096];
    let caps = policy::ChunkCapabilities::default();
    let expected = policy::build_document_csp(&hashes, caps);
    let actual = adapted::build_document_csp(&hashes, caps);
    assert!(chunks::took("web_chunks_header"));
    assert_eq!(expected, actual);
    println!("{}", actual.unwrap().len());
}
