impl Navigation {
    fn packet(
        &self,
        reader: &ReaderProjection,
        numbers: &NodeNumbers,
        sides: &Sides,
    ) -> Result<packet::Packet, String> {
        let mut p = packet::Packet::new(self.nodes.keys().copied().collect());
        p.check()?;
        for (&node, n) in self.nodes.iter() {
            let mut r = [0; 32];
            let at = p.at(node) as usize;
            r[0] = node;
            if let Some(row) = numbers.resolve(reader, node).and_then(|id| reader.get(id)) {
                r[1] = row
                    .layout
                    .and_then(|l| l.parent)
                    .and_then(|id| reader.get(id))
                    .map_or(0, |n| p.at(n.number));
                r[2] = 1;
                r[17] = p.word(&row.properties, StringProperty::NavigationBack);
                r[18] = row
                    .layout
                    .filter(|l| l.text.own_weight())
                    .map_or(0, |l| u32::from(l.text.start.weight));
                r[21] = p.column(&row.properties, PropId::SearchResultsPlacement);
                r[22] = p.column(&row.properties, PropId::AccessibilityControls);
            }
            if let Some((_, s)) = sides.texts.get(&u64::from(node)) {
                r[19] = p.text(s);
            }
            if let Some((_, s)) = sides.labels.get(&u64::from(node)) {
                r[20] = p.text(s);
            }
            p.words[at..at + 32].copy_from_slice(&r);
            n.attach(&mut p, at, true);
        }
        p.check()?;
        let status = ce_native_abi::ce_native_resolve_edges(&p.words, &mut p.edges)
            .map_err(|e| format!("{e:?}"))?;
        if status != 0 {
            return Err(format!("navigation projection refused {status}"));
        }
        Ok(p)
    }
}
