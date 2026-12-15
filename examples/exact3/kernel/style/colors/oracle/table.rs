impl Table {
    fn event(&mut self, code: u32, arg: u32) -> u64 {
        k::ks_wide_table(code, arg, &mut self.state).unwrap()
    }
    fn register(&mut self, mark: WideMark) -> u64 {
        let token = self.event(3, 0);
        self.holders.insert(token, Box::new(mark));
        token
    }
    pub(in crate::style) fn intern(&mut self, value: WideValue) -> Option<u16> {
        let found = self.by_text.get(&value.text).copied();
        let slot = loop {
            let flags = found.is_some() as u32
                | ((!self.holders.is_empty()) as u32) << 1
                | ((!self.free.is_empty()) as u32) << 2;
            match self.event(0, flags) {
                1 => break found.unwrap(),
                2 => self.sweep(),
                3 => break self.free.pop().unwrap(),
                4 => {
                    self.slots.push(Slot {
                        value: None,
                        generation: 0,
                        minted: 0,
                    });
                    break (self.slots.len() - 1) as u16;
                }
                5 => {
                    let text = &value.text;
                    crate::diagnostic(format_args!("exact: the wide colour table is full ({WIDE_CAP} colours held); {text} refused, and the row keeps its value (LLP 1121 stage 4)"));
                    return None;
                }
                6 => return None,
                _ => panic!(),
            }
        };
        let s = &mut self.slots[slot as usize];
        if found.is_none() {
            self.by_text.insert(value.text.clone(), slot);
            s.value = Some(Arc::new(value));
        }
        s.minted = self.state[0];
        let me = std::thread::current().id();
        if self.holder_threads.contains_key(&me) {
            self.batches.entry(me).or_insert(s.minted);
        }
        Some(id(slot, s.generation))
    }
}
