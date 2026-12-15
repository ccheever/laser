// Some consumers import constants by name. Get them from K at build time.
fn main() {
    for (i, (name, ty)) in [
        ("UNIT", "usize"),
        ("MAX_RECORD", "u64"),
        ("LIGHT_RECORD", "u64"),
        ("REPLAY_BYTES", "u64"),
        ("SLICE_RECORDS", "u64"),
        ("CALL_UNITS", "u64"),
        ("FILL_WAITS", "u32"),
        ("JUMPS", "u32"),
        ("LIGHT_BYTES", "u64"),
    ]
    .iter()
    .enumerate()
    {
        let value = fh_k::fh_constant(1 + i as u32).unwrap();
        println!("pub(crate) const {name}: {ty} = {value};");
    }
}
