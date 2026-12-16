// Typed views have to remain borrowable for &str, &[Item] and iter().
// K supplies every append and the source, style, kind and UTF-16 rows.
struct Collector(alloc::rc::Rc<core::cell::RefCell<paragraph_k::store::host::Session>>);

impl Default for Collector {
    fn default() -> Self {
        let mut session = paragraph_k::store::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(alloc::rc::Rc::new(core::cell::RefCell::new(session)))
    }
}

impl Clone for Items {
    fn clone(&self) -> Self {
        let mut copy = Self::default();
        if let Some(arena) = &self.releases {
            copy.attach_releases(arena.clone());
        }
        for row in self.iter() {
            if row.kind == ItemKind::Text {
                copy.push_text(&self.text[row.bytes.clone()], row.source.start, row.style);
            } else {
                copy.push(row.kind.clone(), row.source.clone(), row.style);
            }
        }
        if self.contiguous.get().is_some() {
            copy.items();
        }
        copy
    }
}

impl Items {
    pub(crate) fn descriptor(&self, i: usize, item: &Item, styles: &[TextStyle]) -> [u32;10] {
        let (node, paint) = match item.kind {
            ItemKind::InlineBoxStart {node, paint_only, ..} => (node, paint_only),
            ItemKind::InlineBoxEnd {node, ..} => (node, false),
            _ => (NodeKey::default(), false),
        };
        let mode = styles.get(item.style).map_or(u32::MAX, |s| s.white_space as u32);
        let mut row = [0;10];
        assert!(self.collector.0.borrow_mut().descriptor(
            0, i.try_into().unwrap(), mode, node.index, node.generation, paint, &mut row,
        ).unwrap());
        row
    }

    pub(crate) fn projected_item(&self, i: u32) -> &Item {
        let page = self.collector.0.borrow_mut().page(0, i).unwrap();
        let offset = self.collector.0.borrow_mut().position(0, i).unwrap();
        &self.items[page as usize][offset as usize]
    }
}
