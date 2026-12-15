// Compile the pinned downstream invocation using the unmodified Rust macro.
#[path = "../../../../../../rust/game/core/src/sampling.rs"]
mod sampling;

use crate::ffi as k;
pub fn check() {
    let mut pool = [0; 16384];
    let m = k::gm_mix_text(&mut pool).unwrap();
    let s = k::gm_sampling_text(&mut pool[m.size as usize..]).unwrap();
    assert_eq!((m.status, s.status), (0, 0));
    let len = (m.size + s.size) as usize;
    let mut joined = vec![0; len];
    let spans = [0, m.size as u32, m.size as u32, len as u32];
    let r = k::gm_shader_text(&pool, &spans, &mut joined).unwrap();
    assert_eq!((r.status, r.size), (0, len as u64));
    let want = exact_game_math::shader_text!(exact_game_math::mix::TEXT, sampling::TEXT);
    assert_eq!(joined, want.as_bytes());
    for i in 0..16384u32 {
        let phase = (i % 257) as f32 / 256.;
        let curve = i % 5;
        let start = u32::MAX - 320;
        let tick = start as u64 + u64::from(i % 1024);
        let (lo, hi) = (tick as u32, (tick >> 32) as u32);
        let sub = i * 3;
        let t =
            sampling::exact_track_fraction(lo, hi, phase, start, 0, sub, 901, curve, i % 2 == 0);
        let f = k::gm_exact_track_fraction(lo, hi, phase, start, 0, sub, 901, curve, i % 2 == 0)
            .unwrap();
        assert_eq!(f.to_bits(), t.to_bits());
        let val = k::gm_exact_track_f32(-3.0, 70.0, f, curve).unwrap();
        assert_eq!(
            val.to_bits(),
            sampling::exact_track_f32(-3.0, 70.0, t, curve).to_bits()
        );
        let colour = k::gm_exact_track_colour(i, 0xfec351ac, f, curve).unwrap();
        assert_eq!(
            colour,
            sampling::exact_track_colour(i, 0xfec351ac, t, curve)
        );
    }
    println!("16384 downstream sampling cases and joined shader text");
}
