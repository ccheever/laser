// The session vectors come from the probe harvest.py runs inside a scratch
// copy of the crates, since what it records is private. This step only
// confirms that each file the tests replay was written.
fn main() {
    for name in ["gates", "queues", "seeks", "seeks_b"] {
        let bytes = std::fs::read(format!("{name}.bin")).expect("probe output");
        assert!(bytes.len() > 64 && bytes.len() % 8 == 0, "{name}.bin");
    }
}
