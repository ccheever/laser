use exact_gpu_web_fixture::ffi;
fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut buf = vec![0; 8192];
    for (i, name) in ["reply-schema.mjs", "tests/reply-cases.hex.txt"]
        .iter()
        .enumerate()
    {
        let n = ffi::wf_file(i as u32, &mut buf).unwrap();
        assert_ne!(n, 0);
        std::fs::write(root.join(name), &buf[..n as usize]).unwrap();
    }
}
