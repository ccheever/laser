        let (tag, payload, node, generation, flag) = kind.te_fields();
        let mut buf = [0; 4];
        let s: &str = match engine_k::te_items_push(tag, payload).unwrap() {
            -2 => panic!("use push_text for text"),
            -1 => {
                // K requested an edge. Keep initialized slots beyond its
                // committed prefix for the next loan at this nesting depth.
                let position = self.items.len() as u64;
                let committed = loop {
                    let answer = engine_k::te_inline_update(
                        &mut self.open, self.open_depth, tag, node, generation, flag, position
                    ).unwrap();
                    if answer != -2 {
                        break u64::try_from(answer).expect("invalid inline stack");
                    }
                    self.open.push(Default::default());
                };
                self.open_depth = committed as u32;
                if committed >> 32 != 0 {
                    self.push(ItemKind::EmptyInline { decorated: committed >> 32 == 2 },
                              source.start..source.start, style);
                }
                ""
            }
            cp => char::from_u32(cp as u32).unwrap().encode_utf8(&mut buf),
        };
