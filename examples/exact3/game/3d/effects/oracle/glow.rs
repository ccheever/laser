// Observe the test's shader/curve comparison without changing its loop bounds.
use exact_game_3d::{glow_drawn, glow_words, Glow};
use exact_game_core::*;
include!("original_tests.rs");
type T = Track<[f32; 3]>;
fn input(t: &T) -> [u32; 11] {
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
fn reading(out: &mut Vec<u32>, words: [u32; 12], tick: u64, phase: f32) {
    out.extend(words);
    out.extend([tick as u32, (tick >> 32) as u32, phase.to_bits()]);
    out.extend(glow_drawn(&words, tick, phase).map(f32::to_bits));
}
fn write(file: &str, words: &[u32]) {
    std::fs::write(
        file,
        words
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
fn main() {
    assert_eq!(first_difference(|_, _| {}), None);
    let high = first_difference(|w, _| w[9] = 0).unwrap();
    let quant = first_difference(|_, p| *p = 0.).unwrap();
    let mut classes = vec![];
    let mut clocks = vec![];
    let mut extra = vec![];
    for track in tracks() {
        let t = Glow::new(track).emissive;
        let words = glow_words(&t);
        // Display clocks are byte-aligned. Public callers can also
        // supply phases falling between 16-bit interpolation units.
        reading(&mut extra, words, t.start.0 + 1, 0.12345678);
        classes.extend(input(&t));
        classes.extend(words);
        let start = t.start.0.saturating_sub(2);
        let end = t.start.0 + u64::from(t.ticks) + 3;
        classes.push((end - start) as u32);
        for tick in start..end {
            let mut acc = 0xcbf29ce484222325u64;
            let mut edges = vec![];
            for byte in 0..256u32 {
                let phase = byte as f32 / 256.0;
                let want = t.at(Tick(tick), phase).map(f32::to_bits);
                let got = glow_drawn(&words, tick, phase).map(f32::to_bits);
                assert_eq!(got, want);
                for w in got {
                    acc = (acc ^ u64::from(w)).wrapping_mul(0x100000001b3);
                }
                if byte == 0 || byte == 255 {
                    edges.extend(got);
                }
            }
            clocks.extend([
                tick as u32,
                (tick >> 32) as u32,
                acc as u32,
                (acc >> 32) as u32,
            ]);
            clocks.extend(edges);
        }
    }
    let mut lost = glow_words(&tracks()[6]);
    lost[9] = 0;
    reading(&mut extra, lost, high.0, high.1 as f32 / 256.);
    reading(&mut extra, glow_words(&tracks()[0]), quant.0, 0.);
    let mut t = tracks()[0];
    t.start = Tick(u32::MAX as u64 - 1);
    t.phase = Phase::from_bits(u16::MAX);
    t.ticks = u32::MAX;
    t.value = [-0., f32::MAX, -f32::MAX];
    t.target = [0., -f32::MAX, f32::MAX];
    for tick in [0, u32::MAX as u64 - 1, 1 << 32, 1 << 33, u64::MAX] {
        for phase in [0., 0.5, 1.] {
            reading(&mut extra, glow_words(&t), tick, phase);
        }
    }
    assert_eq!(classes.len(), 7 * 24);
    assert_eq!(clocks.len(), 190 * 10);
    write("tracks.bin", &classes);
    write("clocks.bin", &clocks);
    write("drawn.bin", &extra);
}
