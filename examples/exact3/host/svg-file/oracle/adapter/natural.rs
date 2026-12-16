impl Natural {
    fn unpack(a: [u32; 9]) -> Self {
        Self {
            width: (a[0] & 1 != 0).then(|| f32::from_bits(a[1])),
            height: (a[0] & 2 != 0).then(|| f32::from_bits(a[2])),
            view_box: (a[0] & 4 != 0).then(|| std::array::from_fn(|i| f32::from_bits(a[i + 3]))),
        }
    }
    pub fn read(attrs: &[(String, String)]) -> Self {
        let mut dst = [0; 9];
        let mut seen = 0;
        for (k, v) in attrs {
            seen = ffi::svg_read_attr(k.as_bytes(), v.as_bytes(), seen, &mut dst).unwrap();
            assert_ne!(seen, u32::MAX);
        }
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
    if bytes.len() <= PAGE {
        return ffi::svg_sniff(bytes).unwrap();
    }
    let prefix = &bytes[..4096];
    if ffi::svg_head_cut(prefix).unwrap() != 2 {
        return ffi::svg_sniff(prefix).unwrap();
    }
    Pages::collect(bytes, true, true, PAGE).is_ok_and(|p| ffi::svg_long_head(&p.tape).unwrap())
}
pub fn natural(s: &[u8]) -> Option<Natural> {
    if s.len() > PAGE && !sniff(s) {
        return None;
    }
    let pages = Pages::new(s, true).ok()?;
    let s = &pages.tape;
    let size = scan_capacity(s.len()).ok()?;
    let mut data = vec![0; size];
    let mut rows = vec![0; 96];
    let mut dst = [0; 9];
    loop {
        match ffi::svg_natural(s, &mut data, &mut rows, &mut dst).unwrap() {
            0 => return Some(Natural::unpack(dst)),
            1 => rows.resize(crate::next_capacity(rows.len()).ok()?, 0),
            _ => return None,
        }
    }
}
