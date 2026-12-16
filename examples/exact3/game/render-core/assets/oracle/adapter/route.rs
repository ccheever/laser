        let (headers, counts): (Vec<_>, Vec<_>) = self.slots.iter()
            .map(|s| (s.registered.header, u32::try_from(s.registered.arrays.len()).unwrap()))
            .unzip();
        let hits: Vec<u8> = self.slots.iter().flat_map(|s| &s.registered.arrays)
            .map(|a| u8::from(same_name(a.name, name))).collect();
        let selected = k::rc_assets_route(&headers, &counts, &hits,
            self.producer_of.next(), self.identity).unwrap();
        let found = (selected != u64::MAX).then_some(((selected >> 32) as usize, selected as u32 as usize));
