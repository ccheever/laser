impl<const SELECT: u32> Sites<SELECT> {
    pub(super) fn publish_tab_bars(
        &self,
        reader: &ReaderProjection,
        numbers: &NodeNumbers,
        tables: &mut Tables,
    ) {
        #[cfg(exact_canvas_images)]
        let portable = self.portable_symbols;
        #[cfg(not(exact_canvas_images))]
        let portable = false;
        let (p, roots, entries, routes) = inputs(&self.plan, reader, numbers, tables);
        if p.overflow {
            return;
        }
        let mut dst = vec![0; p.words.len()];
        let mut stack = vec![0; p.words.len()];
        let mut work = vec![0; p.words.len() / 32];
        let mut bytes = vec![0; p.pool.len() + p.words.len()];
        loop {
            let status = ce_native_abi::ce_publish_tab_bars(
                &p.words,
                &p.edges,
                &roots,
                &entries,
                &routes,
                &p.pool,
                cfg!(exact_canvas_images),
                portable,
                &mut stack,
                &mut work,
                &mut dst,
                &mut bytes,
            )
            .unwrap();
            if status != 1 {
                assert_eq!(status, 0);
                break;
            }
            bytes.resize(bytes.len() * 2, 0);
        }
        let s = &mut tables.sides;
        s.tab_bars.clear();
        s.tab_bar_items.clear();
        s.tab_bar_accessories.clear();
        if dst[0] == 0 {
            return;
        }
        let bar = p.words[dst[0] as usize];
        if dst[6] != 0 {
            side(s, Covered::new(bar, dst[6]));
        }
        if dst[2] != 0 {
            side(s, TabBarAccessory::new(dst[2], bar));
        }
        side(s, TabBar::new(bar, dst[1], dst[2], dst[3], dst[4], dst[5]));
        for (&node, &i) in &p.ids {
            let a = &dst[i as usize..];
            if a[0] != 0 {
                let text = &bytes[a[3] as usize..(a[3] + a[4]) as usize];
                insert(
                    s,
                    TabBarItem::new(node, bar, a[1], a[2]),
                    String::from_utf8(text.to_owned()).unwrap(),
                );
            }
        }
    }
}
