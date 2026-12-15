use exact_web_motion::codec::{node_from_f64, MAX_SAFE_JS_INT};
fn emit(x: f64) {
    println!(
        "{:016x} {:016x}",
        x.to_bits(),
        node_from_f64(x).unwrap_or(u64::MAX)
    );
}
fn main() {
    // tests.rs gesture_program_codec_validates_nodes_and_encodes_all_tags
    for x in [
        0.,
        42.,
        MAX_SAFE_JS_INT,
        f64::NAN,
        f64::INFINITY,
        -1.,
        1.5,
        MAX_SAFE_JS_INT + 2.,
        -0.,
        1.,
        MAX_SAFE_JS_INT + 1.,
        f64::NEG_INFINITY,
        f64::from_bits(1),
        f64::from_bits(1.0f64.to_bits() - 1),
    ] {
        emit(x);
    }
    let mut s = 0x70b53u64;
    for _ in 0..64 {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
        emit(f64::from_bits(s));
        emit((s >> 11) as f64);
    }
}
