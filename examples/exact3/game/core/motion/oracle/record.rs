include!("inputs.rs");

fn main() {
    let mut rows = Vec::new();
    for start in STARTS.map(Tick) {
        for tick in DURATIONS.iter().flat_map(|&n| cases(start,n)) {
            let ((tl,th),(sl,sh)) = (words(tick),words(start));
            let started = sampling::exact_track_started(tl,th,sl,sh);
            for word in [tl,th,sl,sh,started as u32] {
                rows.extend(word.to_le_bytes());
            }
        }
    }
    std::fs::write("words.bin",rows).unwrap();
    std::fs::write("sampling.wgsl",sampling::TEXT).unwrap();
}
