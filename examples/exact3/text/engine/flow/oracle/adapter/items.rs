    pub fn utf16_offset(&self, byte: usize) -> Option<usize> {
        let pairs = self.utf16.get_or_init(|| {
            let mut pairs = vec![0; self.text.len() + 1];
            let n = engine_k::te_items_utf16_map(self.text.as_bytes(), &mut pairs).unwrap();
            pairs.truncate(n.try_into().unwrap());
            pairs
        });
        engine_k::te_items_utf16_offset(pairs, byte.try_into().ok()?).unwrap().try_into().ok()
    }

    pub fn push_text(&mut self, s: &str, source: usize, style: usize) {
        let mut at = 0;
        while (at as usize) < s.len() {
            let r = engine_k::te_items_push_text(
                s.as_bytes(), at, source.try_into().unwrap(), style.try_into().unwrap()
            ).unwrap();
            let kind = match r.kind {
                0 => ItemKind::Text,
                5 => ItemKind::ForcedBreak,
                6 => ItemKind::Tab,
                7 => ItemKind::SoftHyphen,
                8 => ItemKind::BidiControl(char::from_u32(r.payload).unwrap()),
                _ => panic!("item batch refused"),
            };
            self.append(kind, &s[r.start as usize..r.end as usize],
                        r.source_start as usize..r.source_end as usize, r.style as usize);
            at = r.end;
        }
    }
