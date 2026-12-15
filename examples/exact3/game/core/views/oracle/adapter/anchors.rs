        // Each page has bounded offsets. A name crossing an ABI loan
        // boundary gets consecutive private pages, split at scalar boundaries.
        let split = name.len() > ANCHOR_BYTES;
        let mut rest = name;
        loop {
            let (part, tail) = rest.split_at(rest.floor_char_boundary(ANCHOR_BYTES));
            if split || self.anchors.last().is_none_or(|p| {
                p.split || p.table.len() == 6 * 256 || p.names.len() + part.len() > ANCHOR_BYTES
            }) {
                self.anchors.push(AnchorPage {
                    table: Vec::new(), names: Vec::new(), split, more: !tail.is_empty(),
                });
            }
            let page = self.anchors.last_mut().unwrap();
            let count = page.table.len() / 6;
            let used = page.names.len();
            page.table.resize(page.table.len() + 6, 0);
            page.names.resize(used + part.len(), 0);
            let rc = crate::kv::gc_views_anchor_store(
                &mut page.table, &mut page.names, count as u32, used as u32,
                part.as_bytes(), rect.x, rect.y, rect.width, rect.height,
            ).unwrap();
            assert_eq!(rc, 0);
            if tail.is_empty() { break; }
            rest = tail;
        }
        self.anchor_revision = Some(AnchorRevision(std::sync::Arc::new(())));
        self
