        use core::fmt::Write;
        let keys = self.order();
        let mut owner = self.owner.borrow_mut();
        let required = owner.fingerprint(0, &mut []).unwrap();
        let mut words = vec![0; usize::try_from(required).unwrap()];
        assert_eq!(owner.fingerprint(0, &mut words).unwrap(), required);
        let mut offsets = [0; 6];
        assert!(native::ffi::cp_index_decode(&words, &mut offsets).unwrap());
        let [n, _, _, sums, measured, last] = offsets.map(|i| i as usize);
        work::count(words[last]);
        assert_eq!(n, keys.len());
        let mut data = String::new();
        let mut ends = Vec::new();
        let mut scalar = |v: &dyn core::fmt::Debug| {
            write!(data, "{v:?}").unwrap();
            ends.push(u32::try_from(data.len()).unwrap());
        };
        for key in keys.iter() {
            scalar(key);
        }
        for i in 0..n {
            let mut w = [0; 3];
            assert!(native::ffi::cp_index_decode_row(&words, i as u32, &mut w).unwrap());
            scalar(&f64::from_bits(w[0]));
        }
        for &bits in &words[sums..measured] {
            scalar(&f64::from_bits(bits));
        }
        let render = |dst: &mut [u8]| {
            native::ffi::cp_index_render(&words, data.as_bytes(), &ends, dst).unwrap()
        };
        let needed = render(&mut []);
        assert_ne!(needed, 0);
        let mut out = vec![0; usize::try_from(needed).unwrap()];
        assert_eq!(render(&mut out), needed);
        String::from_utf8(out).unwrap()
    }
}
