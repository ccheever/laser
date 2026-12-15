// Fixed seed, instrumented separately from the adapter's call witnesses.
use exact_game_core::sampling as rust;
include!(env!("MOTION_ABI"));
use ffi as k;

fn equal(a: f32, b: f32) {
    if a.is_nan() {
        assert!(b.is_nan(), "expected NaN, got {b:?}");
    } else {
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

fn main() {
    for (tick, start, ticks, bits) in [(0, 0, 10, 0x3dcccccd), (5, 65535, 7, 0x3f36db92)] {
        let expected = rust::exact_track_fraction(tick, 0, 1., 0, 0, start, ticks, 0, true);
        assert_eq!(expected.to_bits(), bits);
        equal(
            expected,
            k::gc_sampling_exact_track_fraction(tick, 0, 1., 0, 0, start, ticks, 0, true).unwrap(),
        );
    }
    assert!(!k::gc_motion_replay(&[], &[]).unwrap());
    assert_eq!(k::gc_motion_retain(&[], false, 46).unwrap(), 46);
    assert!(!k::gc_motion_running(&[], 16, 1, false).unwrap());
    assert_eq!(k::gc_motion_end(&[], 16).unwrap(), 0);
    let mut loan = [0; 20];
    loan[0] = 17;
    assert!(!k::gc_motion_copy(&loan, &mut [0; 20]).unwrap());
    loan[0] = 16;
    assert!(k::gc_motion_copy(&loan, &mut [0; 20]).unwrap());

    let mut seed = 0x3fea4928u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut root = [0; 1104];
    let mut batch = [0; 1104];
    let mut key = [0u8; 4096];
    let mut answer = [0u8; 4096];
    let mut nan = 0;
    const N: usize = 1_000_000;
    for i in 0..N {
        let (start, high) = (next(), next());
        let tick = start.wrapping_add(next() % 1024);
        let hi = high.wrapping_add(u32::from(tick < start));
        let phase = match i % 8 {
            0 => 1.,
            1 => -0.,
            2 => f32::NAN,
            3 => f32::from_bits(next()),
            _ => (next() >> 8) as f32 / 16777216.,
        };
        let (part, ticks, curve, full) =
            (next() & 65535, next() % 2048, next() % 7, next() & 1 == 0);
        let f = rust::exact_track_fraction(tick, hi, phase, start, high, part, ticks, curve, full);
        assert!(k::gc_sampling_accept_fraction(tick, hi, phase, start, high, part, ticks).unwrap());
        equal(
            f,
            k::gc_sampling_exact_track_fraction(
                tick, hi, phase, start, high, part, ticks, curve, full,
            )
            .unwrap(),
        );
        let (a, b) = (next(), next());
        let (x, y) = (f32::from_bits(a), f32::from_bits(b));
        let value = rust::exact_track_f32(x, y, f, curve);
        equal(
            value,
            k::gc_sampling_exact_track_f32(x, y, f, curve).unwrap(),
        );
        nan += usize::from(f.is_nan()) + usize::from(value.is_nan());
        assert_eq!(
            rust::exact_track_colour(a, b, f, curve),
            k::gc_sampling_exact_track_colour(a, b, f, curve).unwrap()
        );

        // Opaque binary owner keys cross the ABI twice and survive publication.
        let n = if i % 1024 == 0 {
            4096
        } else if i % 2 == 0 {
            [0, 1, 7, 8, 9, 63, 64, 65, 127, 128, 129][(i / 2) % 11]
        } else {
            (next() % 257) as usize
        };
        for byte in &mut key[..n] {
            *byte = next() as u8;
        }
        assert!(k::gc_motion_init(&mut root, true, 0).unwrap());
        assert_eq!(k::gc_motion_begin(&mut root, &mut batch, 0).unwrap(), 1);
        assert_eq!(
            k::gc_motion_stage(&root, &mut batch, 1, true, a, b, &key[..n], 12, true, 39).unwrap(),
            0
        );
        let need = k::gc_motion_seal(&mut root, &mut batch, &[]).unwrap();
        assert!((16..=root.len() as u64).contains(&need));
        assert!(k::gc_motion_publish(&mut root, &mut batch, &[], 1).unwrap());
        let row = k::gc_motion_seen(&root).unwrap();
        assert!(k::gc_motion_key(&root, row, &mut answer[..n]).unwrap());
        assert_eq!(key[..n], answer[..n]);
    }
    assert!(nan > 0);
    println!("{N} sampling triples, {nan} NaN results, {N} binary keys");
}
