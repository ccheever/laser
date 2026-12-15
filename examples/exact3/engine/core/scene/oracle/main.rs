// The scene vectors come from the probes harvest.py runs inside scratch
// copies of the crate, since the directory and the compose decisions they
// record are private. This step only confirms that each file the tests
// replay was written.
fn main() {
    for name in ["trees", "trees_b", "trees_c", "trees_d", "trees_e", "decisions"] {
        let bytes = std::fs::read(format!("{name}.bin")).expect("probe output");
        assert!(bytes.len() > 64 && bytes.len() % 8 == 0, "{name}.bin");
    }
}
