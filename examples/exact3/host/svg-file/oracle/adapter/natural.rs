impl Natural {
    fn unpack(a: [u32; 9]) -> Self {
        Self {
            width: (a[0] & 1 != 0).then(|| f32::from_bits(a[1])),
            height: (a[0] & 2 != 0).then(|| f32::from_bits(a[2])),
            view_box: (a[0] & 4 != 0).then(|| std::array::from_fn(|i| f32::from_bits(a[i + 3]))),
        }
    }
    pub fn read(attrs: &[(String, String)]) -> Self {
        let mut keys = String::new();
        let mut values = String::new();
        let mut rows = vec![];
        for (k, v) in attrs {
            let a = u32::try_from(keys.len()).expect("SVG name offset exceeds u32");
            let c = u32::try_from(values.len()).expect("SVG value offset exceeds u32");
            keys.push_str(k);
            values.push_str(v);
            rows.extend([4, 0, a, u32::try_from(keys.len()).expect("SVG name offset exceeds u32"), c, u32::try_from(values.len()).expect("SVG value offset exceeds u32")]);
        }
        let mut dst = [0; 9];
        assert!(ffi::svg_read(keys.as_bytes(), values.as_bytes(), &rows, &mut dst).unwrap());
        Self::unpack(dst)
    }
    pub fn size(&self) -> (f32, f32) {
        let mut a = [0; 9];
        if let Some(w) = self.width {
            a[0] |= 1;
            a[1] = w.to_bits();
        }
        if let Some(h) = self.height {
            a[0] |= 2;
            a[2] = h.to_bits();
        }
        if let Some(v) = self.view_box {
            a[0] |= 4;
            a[3..7].copy_from_slice(&v.map(f32::to_bits));
        }
        assert!(ffi::svg_size(&mut a).unwrap());
        (f32::from_bits(a[7]), f32::from_bits(a[8]))
    }
}

pub fn sniff(bytes: &[u8]) -> bool {
    ffi::svg_sniff(bytes).unwrap()
}
pub fn natural(s: &[u8]) -> Option<Natural> {
    let size = scan_capacity(s.len()).ok()?;
    let mut data = vec![0; size];
    let mut rows = vec![0; 96];
    let mut dst = [0; 9];
    loop {
        match ffi::svg_natural(s, &mut data, &mut rows, &mut dst).unwrap() {
            0 => return Some(Natural::unpack(dst)),
            1 => rows.resize(rows.len() * 2, 0),
            _ => return None,
        }
    }
}
