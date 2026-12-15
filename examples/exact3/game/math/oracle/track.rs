// Compile the pinned downstream invocation using the unmodified Rust macro.
mod sampling {
    include!(concat!(env!("O"), "/sampling.rs"));
}

use crate::ffi as k;
pub fn check() {
    // Laser verify --explain finds these outside both functions' domains.
    // Rust checks overflow even in the release profile.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let subtract =
        std::panic::catch_unwind(|| exact_game_math::mix::exact_colour_channel(0, 0, 257));
    let product =
        std::panic::catch_unwind(|| exact_game_math::mix::exact_colour_channel(u32::MAX, 0, 0));
    let channel =
        std::panic::catch_unwind(|| exact_game_math::mix::exact_colour_channel(2, 16, 2147483647));
    let past = std::panic::catch_unwind(|| sampling::exact_track_past(0, 1, 2, 16));
    std::panic::set_hook(hook);
    assert!(subtract.is_err() && product.is_err());
    for (a, b, w) in [(0, 0, 257), (u32::MAX, 0, 0)] {
        assert!(matches!(
            k::gm_exact_colour_channel(a, b, w),
            Err(k::LaserError::OverflowTrap)
        ));
    }
    assert!(channel.is_err() && past.is_err());
    assert!(matches!(
        k::gm_exact_colour_channel(2, 16, 2147483647),
        Err(k::LaserError::OverflowTrap)
    ));
    assert!(matches!(
        k::gm_exact_track_past(0, 1, 2, 16),
        Err(k::LaserError::OverflowTrap)
    ));
    println!("4 out-of-domain overflow refusals matched");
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
