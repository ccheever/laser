// Separate high-memory comparison. Run with ./check.sh large on a
// 64-bit machine with room for the original, Rust output and K output.
fn main() {
    let n = u32::MAX as usize + 1;
    let mut origin = String::with_capacity(n);
    origin.push_str("https://");
    origin.extend(std::iter::repeat_n('x', n - origin.len()));
    let hashes = [policy::inline_digest(b"test")];
    let h = [hashes[0].as_str()];
    let c = policy::ChunkCapabilities::default();
    let words = [origin.as_str(), origin.as_str(), "ws://tail"];
    let rust = policy::build_document_csp_with_connect(&h, c, &words).unwrap();
    let actual = adapted::build_document_csp_with_connect(&h, c, &words).unwrap();
    assert!(chunks::took("web_chunks_header"));
    assert!(rust.len() > n && rust == actual);
    println!(
        "{}",
        serde_json::json!({"origin_bytes":n,"output_bytes":actual.len(),"equal":true})
    );
}
