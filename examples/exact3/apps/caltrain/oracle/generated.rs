include!("inputs.rs");
mod k {
    include!(env!("K_ABI"));
}
fn main() {
    let mut seed = 1902u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut counts = [0u32; 2];
    for i in 0..1_000_000 {
        let mut bytes = Vec::new();
        for _ in 0..next() % 12 {
            match next() % 9 {
                0 => bytes.push((i % 256) as u8),
                1 => bytes.push(b'\n'),
                2 => bytes.extend_from_slice("🌐".as_bytes()),
                3 => bytes.extend_from_slice("é\r\n".as_bytes()),
                _ => bytes.push((next() >> 25) as u8),
            }
        }
        if i == 0 {
            bytes = vec![b'Z'; 131073];
        }
        let size = f32::from_bits(next());
        let width = f32::from_bits(next());
        let tag = next() % 3;
        let offer = [
            AxisOffer::Definite(width),
            AxisOffer::MinContent,
            AxisOffer::MaxContent,
        ][tag as usize];
        let has = next() % 16 != 0;
        if !has {
            bytes.clear()
        }
        let mut result = [0; 3];
        let ok = k::cal_measure(
            &bytes,
            tag,
            width.to_bits(),
            size.to_bits(),
            has,
            &mut result,
        )
        .unwrap();
        let text = std::str::from_utf8(&bytes);
        assert_eq!(ok, text.is_ok(), "input {i}: {bytes:?}");
        counts[ok as usize] += 1;
        if let Ok(s) = text {
            let m = measure(s, size, offer, has, |r| {
                caltrain::MonospacePlatform.measure(r)
            });
            for (got, want) in result.into_iter().zip([m.width, m.height, m.baseline]) {
                assert!(
                    got == want.to_bits() || want.is_nan() && f32::from_bits(got).is_nan(),
                    "input {i}: {s:?} {tag} {width:?} {size:?} {got:x} != {:x}",
                    want.to_bits()
                );
            }
        }
    }
    println!("measure {} {}", counts[0], counts[1]);
}
