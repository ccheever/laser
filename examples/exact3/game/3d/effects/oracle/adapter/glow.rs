// The ABI carries raw IEEE words and a bank index. Preserve the timing
// type and curve enum at the public Rust boundary.
fn raw(t: &Track<[f32; 3]>) -> [u32; 11] {
    let [r, g, b] = t.value.map(f32::to_bits);
    let [x, y, z] = t.target.map(f32::to_bits);
    [
        r,
        g,
        b,
        x,
        y,
        z,
        t.start.0 as u32,
        (t.start.0 >> 32) as u32,
        t.phase.bits() as u32,
        t.ticks,
        t.curve as u32,
    ]
}
fn check(track: &Track<[f32; 3]>) {
    assert_with_values!(
        g3_native::g3_glow_check(g3_native::g3_glow_new(0).unwrap(), &raw(track)).unwrap(),
        "a `Glow`'s emission is finite and not negative",
        "a `Glow`'s emission is finite and not negative: {track:?}"
    );
}
/// A track as the shader reads it, twelve words after the material.
pub fn encode(track: &Track<[f32; 3]>) -> [u32; 12] {
    let mut words = [0; 12];
    assert!(
        g3_native::g3_glow_words(g3_native::g3_glow_new(0).unwrap(), &raw(track), &mut words)
            .unwrap()
    );
    words
}
/// What the shader draws for this track at a displayed time.
pub fn drawn(words: &[u32; 12], tick: u64, phase: f32) -> [f32; 3] {
    let mut rgb = [0; 3];
    assert!(g3_native::g3_glow_drawn(words, tick, phase.to_bits(), &mut rgb).unwrap());
    rgb.map(f32::from_bits)
}
