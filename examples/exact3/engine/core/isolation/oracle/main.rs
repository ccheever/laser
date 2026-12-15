// The isolation vectors come from the probe harvest.py runs inside a scratch
// copy of the crates, since what it records is private. This step only
// confirms that each file the tests replay was written.
fn main() {
    for name in ["arenas", "arenas_b", "acks", "poisons", "poisons_b", "slots"] {
        let bytes = std::fs::read(format!("{name}.bin")).expect("probe output");
        assert!(bytes.len() > 64 && bytes.len() % 8 == 0, "{name}.bin");
    }
}
