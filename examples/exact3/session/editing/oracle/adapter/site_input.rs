struct SiteLoans {
    values: [Option<Vec<u8>>; 8],
    words: [u32; 21],
}
impl SiteLoans {
    fn keys(keys: &[String]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for key in keys {
            bytes.extend(u32::try_from(key.len()).unwrap().to_le_bytes());
            bytes.extend(key.as_bytes());
        }
        bytes
    }
    fn packet(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for value in &self.values {
            if let Some(raw) = value {
                bytes.extend(u32::try_from(raw.len() + 1).unwrap().to_le_bytes());
                bytes.extend(raw);
            } else {
                bytes.extend(0u32.to_le_bytes());
            }
        }
        bytes
    }
    fn references(&self) -> [u32; 8] {
        let mut refs = [0; 8];
        assert!(k::ses_edit_site_refs(&self.packet(), &mut refs).unwrap());
        refs
    }
    fn project(&mut self) {
        for (index, handle) in [0, 3, 6, 10, 11, 12, 13, 15].into_iter().zip(self.references()) {
            self.words[index] = handle;
        }
    }
    fn at(&mut self, offset: usize, place: &Place) {
        self.values[offset / 3] = Some(place.file.as_bytes().to_vec());
        self.words[offset + 1] = place.start;
        self.words[offset + 2] = place.end;
        self.project();
    }
    fn capture(
        place: &Place,
        selected: &exact_session_host::selection::Selected,
        site: &exact_engine_api::Site,
        id: Option<&exact_session_host::selection::Identity>,
    ) -> Self {
        let mut loan = Self {
            values: [
                Some(place.file.as_bytes().to_vec()),
                Some(selected.place.file.as_bytes().to_vec()),
                None,
                selected.node.keys.as_deref().map(Self::keys),
                id.map(|v| Self::keys(&v.keys)),
                selected.node.use_id.map(|n| n.to_le_bytes().to_vec()),
                id.and_then(|v| v.use_id).map(|n| n.to_le_bytes().to_vec()),
                site.instance.as_ref().map(|v| v.use_id.to_le_bytes().to_vec()),
            ],
            words: [0; 21],
        };
        let w = &mut loan.words;
        w[1] = place.start;
        w[2] = place.end;
        w[4] = selected.place.start;
        w[5] = selected.place.end;
        w[9] = u32::from(id.is_some());
        w[14] = u32::from(site.instance.is_some());
        w[17] = u32::from(id.and_then(|v| v.call.as_ref()).is_some());
        w[19] = u32::from(selected.node.test_id.is_some());
        w[20] = selected.node.node.unwrap_or_default();
        loan.project();
        loan
    }
}
