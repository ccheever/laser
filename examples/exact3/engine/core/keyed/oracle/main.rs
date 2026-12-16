// The keyed vectors come from the probes harvest.py runs inside a scratch
// copy of the crates, since what they record is private. This step only
// confirms that each file the tests replay was written.
fn main() {
    for name in [
        "receipts", "receipts_b", "replaces", "replaces_b", "replaces_c", "schedules", "schedules_b", "forests",
        "forests_b", "forests_c",
    ] {
        let bytes = std::fs::read(format!("{name}.bin")).expect("probe output");
        assert!(bytes.len() > 64 && bytes.len() % 8 == 0, "{name}.bin");
    }
}
