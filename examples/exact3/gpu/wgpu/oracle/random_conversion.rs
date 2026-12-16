
#[cfg(test)]
mod mask_probe {
    use super::*;
    include!("dictionary.rs");

    #[test]
    fn seeded_comparisons() {
        let mut state = 20261215u32;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        let mut masks = 0u32;
        for bits in (0u32..65536).chain((0..1_000_000).map(|_| next())) {
            assert_eq!(crate::k::wg_texture_usage(bits).unwrap(),
                       texture_usage(d::TextureUsage(bits)).bits(), "texture {bits:#x}");
            assert_eq!(crate::k::wg_buffer_usage(bits).unwrap(),
                       buffer_usage(d::BufferUsage(bits)).bits().0[0], "buffer {bits:#x}");
            masks += 1;
        }
        let mut requests = 0;
        let mut refused = 0;
        for i in 0..2_000_000 {
            let raw = next();
            let requested = match i % 4 {
                0 => raw,
                1 => raw & 2047,
                2 => raw & 1533,
                _ => (raw & 501) | (1 << (i % 32)),
            };
            let available = next();
            let seed = next() % 13 == 0;
            let got = crate::k::wg_features(requested, available, seed).unwrap();
            let reference = features_inner(d::Capabilities(requested), unpack(available), seed);
            let answer = if got >> 32 == 0 {
                Ok(got as u32)
            } else {
                let mut dst = [0u8; 256];
                let length = reference.as_ref().err().expect("refusal").len();
                let n = crate::k::wg_feature_error((got >> 32) as _, &mut dst[..length]).unwrap();
                Err(String::from_utf8(dst[..n as usize].to_vec()).unwrap())
            };
            refused += u32::from(reference.is_err());
            assert_eq!(answer, reference.map(pack),
                       "case {i}, requested {requested:#x}, available {available:#x}, seed {seed}");
            requests += 1;
        }
        println!("CONVERSIONS {masks} {requests} {refused}");
    }
}
