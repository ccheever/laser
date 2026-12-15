impl Navigation {
    fn packet(
        &self,
        reader: &ReaderProjection,
        numbers: &NodeNumbers,
        sides: &Sides,
    ) -> packet::Packet {
        let mut p = packet::Packet::new(self.nodes.keys().copied().collect());
        for (&node, n) in &self.nodes {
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
            r[3] = n.facts;
            r[4] = n.scrolls as u32;
            p.children(&mut r, &n.children);
            r[7] = n.name.as_ref().map_or(0, |s| p.text(s));
            r[8] = n.disabled as u32;
            r[9] = n.symbol.as_ref().map_or(0, |s| p.text(s));
            if let Some(route) = self.routes.get(&node) {
                r[10] = 1;
                r[11] = route.mode;
                if let Some(key) = route.key {
                    r[12] = 1;
                    r[13] = (key >> 32) as u32;
                    r[14] = key as u32;
                }
                r[15] = route.back.as_ref().map_or(0, |s| p.text(s));
                r[16] = route.scroll_selector.as_ref().map_or(0, |s| p.text(s));
            }
            if let Some((_, s)) = sides.texts.get(&u64::from(node)) {
                r[19] = p.text(s);
            }
            if let Some((_, s)) = sides.labels.get(&u64::from(node)) {
                r[20] = p.text(s);
            }
            p.words[at..at + 32].copy_from_slice(&r);
        }
        p
    }
}
