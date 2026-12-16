pub(crate) struct ViewsScalar {
    pack: Box<dyn Fn(u32) -> Erased>,
    unpack: Box<dyn Fn(&dyn Any) -> Option<u32>>,
}
impl ViewsScalar {
    pub(crate) fn new<L: Look>(pack: fn(u32) -> L, unpack: fn(&L) -> u32) -> Self {
        Self {
            pack: Box::new(move |x| boxed(pack(x))),
            unpack: Box::new(move |x| x.downcast_ref::<L>().map(unpack)),
        }
    }
}

impl Looks {
    // The Rust index is the projection borrowed by instances, row and
    // changes. The birth of a projected row is stable until its removal.
    pub(crate) fn views_replace(
        &mut self,
        layer: &mut crate::layer::host::Session,
        codec: Option<&ViewsScalar>,
        old: &[RowKey],
        new: Vec<Declaration>,
    ) -> (Vec<RowKey>, crate::ViewReport, Vec<u64>) {
        use crate::views_word::Token;
        let mut keys = Vec::with_capacity(new.len());
        for (mut key, mut value, _) in new {
            self.prepare(self.serial);
            let birth = if let Owner::Instance {scope, key: bytes} = &mut key.0 {
                // Retain the same header on repeated declarations. The
                // layer needs only a handle after full segmented comparison.
                for (prior, id) in old {
                    if *id==key.1 {
                        if let Owner::Instance {scope:s,key:k}=prior {
                            if s==scope && k==bytes { *bytes=k.clone(); break; }
                        }
                    }
                }
                let handle=bytes.serial().to_be_bytes();
                let mut canonical=[0;8];
                let born = layer.instance(0, scope.0, scope.1, key.1, self.epoch, self.serial,
                                          &handle, &mut canonical).unwrap();
                assert_ne!(born,0,"instance key refused");
                assert_eq!(handle,canonical);
                born
            } else {
                self.locate(&key).map_or(self.epoch, |i| self.rows.at(i).born)
            };
            let slot = self.locate(&key);
            let raw = value.as_any();
            let custom = codec.and_then(|c| (c.unpack)(raw));
            let pack = |x| match (custom, codec) {
                (Some(_), Some(c)) => (c.pack)(x),
                _ => boxed(Token(x)),
            };
            let (kind, word, equal) = match custom.or_else(|| raw.downcast_ref::<Token>().map(|t|t.0)) {
                Some(word) => (0, u64::from(word), false),
                None => (6, 0, slot.is_some_and(|i| self.rows.at(i).value.same(&*value))),
            };
            let mut out = [0; 2];
            let code = layer.put(0, birth, key.1, self.serial, word, kind, 0, equal, &mut out).unwrap();
            let change = match code {
                5 => Some(Change::Added),
                6 => None,
                7 => Some(Change::Changed),
                _ => panic!("overlay refused {code}"),
            };
            if kind == 0 {
                let mut words = [0;3];
                match layer.read(0, birth, key.1, self.serial, key.1, &mut words).unwrap() {
                    1 => (),
                    2 => panic!("a committed look holds its value"),
                    _ => panic!("published look missing from view"),
                }
                assert_eq!(out[0],words[0]);
                value = pack(words[0] as u32);
                if words[2]!=0 {
                    self.rows.at_mut(slot.unwrap()).value=pack(words[1] as u32);
                }
            }
            // Only project after K has committed this key. Other producer
            // types still require their own clone, empty and drop bodies.
            let mut resolved = if kind == 0 {
                let index = slot.unwrap_or_else(|| self.rows.prepare_insert(key.clone()));
                let spare = match code {
                    5 => Some(pack(out[0] as u32)),
                    7 if self.rows.at(index).before.is_none() => Some(value.empty()),
                    _ => None,
                };
                Resolved { slot: index, born: out[1], added: code == 5,
                    changed: code == 7, spare, same: Some(code == 6) }
            } else {
                self.prepare_row(&key, &*value, (slot, code == 7, None), None, false)
            };
            if let Some(change) = change {
                self.record(&key, change, RowAt { slot: resolved.slot, born: out[1] });
            }
            self.reserve_publish();
            self.publish(&mut value, &mut resolved, None);
            self.finish_overlay_batch();
            keys.push(key);
        }
        let mut removed = vec![0; old.len()];
        let mut report = [0; 4];
        assert!(layer.finish(0, self.serial, &mut removed, &mut report).unwrap());
        self.prepare(self.serial);
        let mut births=Vec::new();
        for &index in &removed[..report[2] as usize] {
            births.push(self.rows.get(&old[index as usize]).unwrap().born);
            self.remove(&old[index as usize], None, &mut Delta::default());
        }
        self.reserve_publish();
        self.finish_overlay_batch();
        let [added, changed, removed, kept] = report;
        (keys, crate::ViewReport { added, changed, removed, kept },births)
    }
}
