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
