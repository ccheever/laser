mod wait_probe {
    use exact_game_core::data::OrderedMap;
    use std::cell::RefCell;
    type Scopes = RefCell<OrderedMap<u32, OrderedMap<u32, u32>>>;
    #[derive(Clone)]
    struct Shelf(bool);
    impl Shelf {
        fn ready(&self) -> bool {
            self.0
        }
    }
    #[derive(Default)]
    struct Requests(u32);
    impl Requests {
        fn view(&self) -> u32 {
            0
        }
        fn update_payload(&mut self, id: u32, bytes: &[u8]) {
            assert_eq!((self.0, id, bytes), (0, 0, &[0; 48][..]));
            self.0 |= 1;
        }
        fn wait_for_ready(&mut self, _: &Scopes, f: impl FnOnce() -> bool) {
            assert!(!f());
            self.0 |= 2;
        }
        fn cancel_wait(&mut self, _: &Scopes) {
            self.0 |= 8;
        }
    }
    struct Pending {
        shelf: Shelf,
        scopes: Scopes,
    }
    impl Pending {
        fn replace(&self, out: &mut Requests, id: u32, next: Option<u32>, removed: bool) {
            // pinned replace
        }
    }
    pub fn cases() {
        for count in [0, 1, 2, 5] {
            for bits in 0..16 {
                let ready = bits & 1 != 0;
                let next = (bits & 2 != 0).then_some(77);
                let removed = bits & 4 != 0;
                let present = bits & 8 != 0;
                if count == 0 && present {
                    continue;
                }
                let mut scopes = OrderedMap::new();
                if count > 0 {
                    let mut entries = OrderedMap::new();
                    let first = (!present) as u32;
                    for id in first..first + count {
                        entries.insert(id, 42);
                    }
                    scopes.insert(0, entries);
                }
                let p = Pending {
                    shelf: Shelf(ready),
                    scopes: RefCell::new(scopes),
                };
                let mut out = Requests::default();
                p.replace(&mut out, 0, next, removed);
                let hold = p.scopes.borrow();
                let entry = hold.get(&0).and_then(|v| v.get(&0));
                if present && entry.is_none() {
                    out.0 |= 4;
                }
                if out.0 & 2 != 0 {
                    assert_eq!(entry, Some(&77));
                }
                super::row("wait", &[bits, count, out.0]);
            }
        }
    }
}
