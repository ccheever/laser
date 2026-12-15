// The counter is injected at the compiled K entry in a scratch object.
// Both adapters must reproduce Rust exactly before checking attribution.
use exact_game_fx::definition::fx_motion;
extern "C" {
    static fx_motion_entries: u32;
}

fn main() {
    let path = std::env::args_os().nth(1).unwrap();
    let data = std::fs::read(path).unwrap();
    assert_eq!(data.len(), 180 * 32);
    let mut matched = 0;
    for row in data.chunks_exact(32) {
        let f = |i: usize| f32::from_le_bytes(row[i..i + 4].try_into().unwrap());
        let next = fx_motion(0., f(0), f(4), f(8), f(12));
        assert_eq!(next.to_bits(), f(24).to_bits(), "motion row {matched}");
        matched += 1;
    }
    // This single-threaded executable reads the counter after every call returned.
    let entries = unsafe { fx_motion_entries };
    println!("{matched} {entries}");
    assert_eq!(entries, matched, "motion bypassed K");
}
