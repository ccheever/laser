        let (headers, counts): (Vec<_>, Vec<u32>) = self.slots.iter()
            .map(|s| (s.registered.header, u32::try_from(s.registered.geometry.len()).unwrap()))
            .unzip();
        let count = k::rc_assets_catalog(&headers, &counts, self.identity, &mut []).unwrap();
        let mut all = vec![0; u32::try_from(count).expect("invalid geometry catalog") as usize];
        assert_eq!(k::rc_assets_catalog(&headers, &counts, self.identity, &mut all).unwrap(), count);
