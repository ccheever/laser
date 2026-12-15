impl ImagePlan<'_, '_> {
    fn resource(&mut self, rid: u32, data: &[u8]) {
        // Each field and leaf consumes at least one wire byte. Lend the
        // remaining text span directly, and publish only a complete walk.
        let first = self.rows.len();
        let start = self.text.len();
        self.text.resize(start + data.len(), 0);
        let mut words = vec![0; data.len() * 8];
        let n = crate::image_plan::web_assets_resource(
            data,
            rid,
            first.try_into().unwrap(),
            start.try_into().unwrap(),
            &mut words,
            &mut self.text[start..],
        )
        .unwrap();
        if n == -2 {
            self.text.truncate(start);
            return;
        }
        let sizes = u64::try_from(n).expect("plan value workspace");
        self.text.truncate(start + sizes as u32 as usize);
        self.rows.extend(
            words
                .chunks_exact(8)
                .take((sizes >> 32) as usize)
                .map(|w| <[u32; 8]>::try_from(w).unwrap()),
        );
    }
}
