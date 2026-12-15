#[cfg(test)]
impl Navigation {
    pub fn publish(
        &self,
        reader: &ReaderProjection,
        numbers: &NodeNumbers,
        sides: &mut Sides,
        pushed: &BTreeSet<u64>,
    ) -> Result<(), String> {
        use std::io::Write;
        let p = self.packet(reader, numbers, sides);
        self.reference_nav(reader, numbers, sides, pushed)?;
        let mut answer = vec![0u32; p.words.len()];
        let mut texts = vec![];
        for (v, s) in sides.chrome.values() {
            let i = p.at(v.node) as usize;
            answer[i..i + 9].copy_from_slice(&[
                1,
                v.bar,
                v.mode,
                v.large,
                v.scroll,
                v.header,
                v.back,
                v.title_weight,
                v.subtitle,
            ]);
            texts.push((i + 9, s));
        }
        for (v, _) in sides.covered.values() {
            answer[p.at(v.node) as usize + 11] = 1;
        }
        for (v, s) in sides.chrome_items.values() {
            let i = p.at(v.node) as usize;
            answer[i + 12..i + 17]
                .copy_from_slice(&[v.route, v.header, v.ordinal, v.flags, v.results]);
            texts.push((i + 17, s));
        }
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::var("CE_NAV").unwrap())
            .unwrap();
        writeln!(
            f,
            "{}",
            serde_json::json!([p.words, p.edges, p.pool, pushed, answer, texts])
        )
        .unwrap();
        Ok(())
    }
}
