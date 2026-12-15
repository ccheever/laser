// The layout vectors come from the probe built by harvest.py inside a scratch
// copy of the crate, since the rows they record are private. This step only
// confirms that the probe wrote each script file the tests replay.
fn main() {
    for name in ["scripts", "scripts_b", "scripts_c"] {
        let bytes = std::fs::read(format!("{name}.bin")).expect("probe output");
        assert!(bytes.len() > 64 && bytes.len() % 8 == 0, "{name}.bin");
    }
}
