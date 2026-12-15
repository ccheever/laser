impl Sizes {
    fn parts(self) -> [(&'static str, u64); 7] {
        static NAMES: std::sync::OnceLock<[String; 7]> = std::sync::OnceLock::new();
        let names = NAMES.get_or_init(|| {
            std::array::from_fn(|i| {
                let mut text = [0; 16];
                let n = ffi::at_part_name(i as u32, &mut text).unwrap();
                String::from_utf8(text[..n as usize].to_vec()).unwrap()
            })
        });
        let values = [
            self.apk,
            self.library,
            self.dex,
            self.resources,
            self.plan,
            self.signature,
            self.zip_overhead,
        ];
        std::array::from_fn(|i| (names[i].as_str(), values[i]))
    }

    fn check(self, ceiling: Self) -> Result<()> {
        let mut dst = [0; 768];
        let n = ffi::at_size_text(
            &self.parts().map(|p| p.1),
            &ceiling.parts().map(|p| p.1),
            &mut dst,
        )
        .unwrap();
        match n {
            0 => Ok(()),
            n => Err(String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap()),
        }
    }
}

pub fn preflight() -> Result<()> {
    let mut req = ffi::at_preflight(0, true).unwrap();
    let mut root = Default::default();
    loop {
        let result = match req {
            0 => return Ok(()),
            1 => workspace().map(|p| root = p),
            2 => sdk::Sdk::resolve(&root, true).map(|_| ()),
            _ => unreachable!(),
        };
        req = ffi::at_preflight(req, result.is_ok()).unwrap();
        if req >= 3 {
            return Err(result.unwrap_err());
        }
    }
}
