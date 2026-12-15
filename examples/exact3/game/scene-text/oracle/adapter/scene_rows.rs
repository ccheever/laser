        let mut keys = crate::index::Index::default();
        for (key, _) in &part.rows {
            keys.push(&key.text, 0, 0);
        }
        let flags = self.seeds.has(Seed::LinearKeyScan) as u32
            | ((unchecked as u32) << 1)
            | ((self.seeds.has(Seed::SegmentsUnbounded) as u32) << 2);
        let (probes, codes) = keys.classify(1, flags);
        self.probe(probes);
        for ((key, value), code) in part.rows.iter().zip(codes) {
            match code >> 32 {
                1 => {
                    refuse(self, key.at, format!("the key `{}` is used twice in the table", key.text),
                           "give each row its own key");
                    continue;
                }
                2 => {
                    self.fail(file, key.at, Fault::syntax(&format!("the key `{}`", key.text), &key_fix()));
                    continue;
                }
                3 => {
                    let first = &part.rows[code as u32 as usize].0.text;
                    self.fail(file, key.at, one_id(first, &key.text, format!("{label} > {}", key.text)));
                    continue;
                }
                0 => {}
                _ => unreachable!("invalid table decision"),
            }
