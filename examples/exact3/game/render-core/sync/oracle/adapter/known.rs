// K owns persistent keys. Only make a typed view for the Rust look-row
// loan on a restart, rollback, or a view's final notification.
#[derive(Default)]
struct KnownSet {
    session: Option<std::cell::RefCell<sync_host::host::Session>>,
    loan: std::cell::OnceCell<Vec<(Owner, u64)>>,
}

impl KnownSet {
    fn is_empty(&self) -> bool {
        self.session
            .as_ref()
            .is_none_or(|s| s.borrow_mut().known_len(0).unwrap() == 0)
    }

    fn insert(&mut self, row: (Owner, u64)) -> bool {
        self.edit(&row, true)
    }
    fn remove(&mut self, row: &(Owner, u64)) -> bool {
        self.edit(row, false)
    }
    fn edit(&mut self, row: &(Owner, u64), add: bool) -> bool {
        self.loan.take();
        let s = self
            .session
            .get_or_insert_with(|| {
                let mut s = sync_host::host::Session::new(1).unwrap();
                s.create(0).unwrap();
                std::cell::RefCell::new(s)
            })
            .get_mut();
        let (instance, hi, lo, key) = match &row.0 {
            Owner::Entity(e) => (false, e.index, e.generation, &[][..]),
            Owner::Instance {
                scope: (hi, lo),
                key,
            } => (true, *hi, *lo, key.as_ref()),
        };
        match s.known(0, instance, hi, lo, key, row.1, add).unwrap() {
            1 => false,
            2 | 3 => true,
            _ => panic!("look membership storage refused"),
        }
    }

    fn iter(&self) -> std::slice::Iter<'_, (Owner, u64)> {
        self.loan
            .get_or_init(|| {
                let Some(session) = &self.session else {
                    return Vec::new();
                };
                let mut s = session.borrow_mut();
                (0..s.known_len(0).unwrap())
                    .map(|i| {
                        let mut row = [0; 4];
                        assert!(s.known_row(0, i, &mut row).unwrap());
                        let [tag, scope, len, look] = row;
                        let (hi, lo) = ((scope >> 32) as u32, scope as u32);
                        let owner = match tag {
                            1 => Owner::Entity(exact_game_core::Entity {
                                index: hi,
                                generation: lo,
                            }),
                            2 => {
                                let mut bytes = vec![0; len as usize];
                                assert!(s.known_key(0, i, &mut bytes).unwrap());
                                Owner::Instance {
                                    scope: (hi, lo),
                                    key: bytes.into(),
                                }
                            }
                            _ => unreachable!(),
                        };
                        (owner, look)
                    })
                    .collect()
            })
            .iter()
    }
}
