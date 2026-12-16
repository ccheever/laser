    pub fn utf16_offset(&self, byte: usize) -> Option<usize> {
        self.collector.0.borrow_mut().offset(0, byte.try_into().ok()?).unwrap().try_into().ok()
    }

    pub fn push_text(&mut self, text: &str, source: usize, style: usize) {
        self.batch(text, source, style, false);
    }

    fn batch(&mut self, text: &str, source: usize, style: usize, controls: bool) {
        let mut owner = self.collector.0.borrow_mut();
        let first = owner.count(0).unwrap();
        assert!(owner.append(0, text.as_bytes(), source.try_into().unwrap(),
                             style.try_into().unwrap(), u32::MAX, controls).unwrap());
        drop(owner);
        self.project_items(first, None);
    }

    pub fn push_bidi_edge(&mut self, mode: UnicodeBidi, direction: Direction, opening: bool,
                          source: usize, style: usize) {
        let (open, close) = crate::bidi::controls(mode, direction);
        self.batch(if opening {open} else {close}, source, style, true);
    }

    pub fn push(&mut self, kind: ItemKind, source: Range<usize>, style: usize) {
        let mut owner = self.collector.0.borrow_mut();
        let first = owner.count(0).unwrap();
        let id = u32::try_from(first).unwrap();
        use ItemKind::*;
        let (tag, payload, node, paint) = match kind {
            Text => panic!("use push_text for text"),
            InlineBoxStart {node, paint_only, ..} => (1, id, node, paint_only),
            InlineBoxEnd {node, ..} => (2, id, node, false),
            EmptyInline {decorated} => (3, decorated as u32, NodeKey::default(), false),
            AtomicInline {node, width, height, baseline, out_of_flow, ..} => {
                let key = owner.add_atomic(0, node.index, node.generation, width.raw(), height.raw(),
                                           baseline.raw(), id, out_of_flow).unwrap();
                (4, u32::try_from(key).unwrap(), node, false)
            }
            ForcedBreak => (5, 0, NodeKey::default(), false),
            Tab => (6, 0, NodeKey::default(), false),
            SoftHyphen => (7, 0, NodeKey::default(), false),
            BidiControl(ch) => (8, ch as u32, NodeKey::default(), false),
        };
        let input = [tag, payload, source.start.try_into().unwrap(), source.end.try_into().unwrap(),
                     style.try_into().unwrap(), node.index, node.generation, paint as u32];
        assert!(owner.insert(0, &input, u32::MAX).unwrap());
        drop(owner);
        self.project_items(first, Some(kind));
    }

    fn project_items(&mut self, first: i64, payload: Option<ItemKind>) {
        let mut owner = self.collector.0.borrow_mut();
        let bytes = usize::try_from(owner.length(0).unwrap()).unwrap();
        let mut text = vec![0; bytes - self.text.len()];
        assert!(owner.text(0, self.text.len() as u32, &mut text).unwrap());
        self.text.push_str(core::str::from_utf8(&text).unwrap());
        let mut page = [0; 7 * 128];
        let count = usize::try_from(owner.count(0).unwrap()).unwrap();
        for start in (first as usize..count).step_by(128) {
            let words = &mut page[..(count-start).min(128)*7];
            assert!(owner.items(0, start as u32, words).unwrap());
            for (offset, row) in words.chunks_exact(7).enumerate() {
                use ItemKind::*;
                let kind = match row[0] {
                    0 => Text,
                    1 | 2 => payload.clone().unwrap(),
                    3 => EmptyInline {decorated: row[1] != 0},
                    4 => {
                        let Some(AtomicInline {vertical_align, ..}) = payload else {unreachable!()};
                        let mut a = [0;7];
                        assert!(owner.atomic(0, row[1], &mut a).unwrap());
                        assert_eq!(a[5] as i64, first);
                        AtomicInline {node: NodeKey {index:a[0],generation:a[1]},
                            width:LayoutUnit::from_raw(a[2] as i32), height:LayoutUnit::from_raw(a[3] as i32),
                            baseline:LayoutUnit::from_raw(a[4] as i32), vertical_align, out_of_flow:a[6]!=0}
                    }
                    5 => ForcedBreak,
                    6 => Tab,
                    7 => SoftHyphen,
                    8 => BidiControl(char::from_u32(row[1]).unwrap()),
                    _ => unreachable!(),
                };
                let item = Item {kind, bytes:row[2] as usize..row[3] as usize,
                                 source:row[4] as usize..row[5] as usize, style:row[6] as usize};
                if let Some(view) = self.contiguous.get_mut() {
                    view.push(item.clone());
                }
                let page_id = owner.page(0, (start+offset) as u32).unwrap() as usize;
                if page_id == self.items.len() { self.items.push(Vec::new()); }
                self.items[page_id].push(item);
            }
        }
    }
}
impl Drop for Items {
    fn drop(&mut self) {
        if let Some(arena) = &self.releases {
            let mut owner = self.collector.0.borrow_mut();
            let mut request = [0; 2];
            match owner.release(0, 0, 0, &mut request).unwrap() {
                1 => (),
                2 => {
                    drop(owner);
                    let collector = self.collector.0.clone();
                    let mut pages = core::mem::take(&mut self.items).into_iter().enumerate();
                    arena.retire_values(core::iter::from_fn(move || {
                        let mut owner = collector.borrow_mut();
                        let id = owner.front(0).unwrap();
                        if id == u32::MAX {
                            assert!(pages.next().is_none());
                            assert!(owner.end_drain(0, &mut request).unwrap());
                            return None;
                        }
                        let (slot, page) = pages.next().expect("missing typed item page");
                        assert_eq!(id as usize, slot);
                        assert!(owner.acknowledge(0, id, page.len() as u32, &mut request).unwrap());
                        Some(page)
                    }));
                }
                _ => panic!("refused item retirement"),
            }
        }
    }
}
