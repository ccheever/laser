        let (tag, payload, node, generation, flag) = kind.te_fields();
        let mut buf = [0;4];
        let s: &str = match engine_k::te_items_push(tag, payload).unwrap() {
            -2 => panic!("use push_text for text"),
            -1 => "",
            cp => char::from_u32(cp as u32).unwrap().encode_utf8(&mut buf),
        };
        let depth = u32::try_from(self.open.len()).unwrap();
        let position = self.items.len() as u64;
        let committed = loop {
            let answer = engine_k::te_inline_update(
                &mut self.open, depth, tag, node, generation, flag, position
            ).unwrap();
            if answer != -2 {
                break u64::try_from(answer).expect("invalid inline stack");
            }
            self.open.push(Default::default());
        };
        self.open.truncate(committed as u32 as usize);
        if committed >> 32 != 0 {
            self.push(ItemKind::EmptyInline { decorated: committed >> 32 == 2 },
                      source.start..source.start, style);
        }
