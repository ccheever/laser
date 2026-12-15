"""Keep source locations and borrowed columns next to opaque K hold slots."""


def holds(s, replace, body):
    s = replace(s, '    fn matches(', '\n}\n\n#[derive(Clone, Copy)]\nstruct Hold', '''
    fn probe(&self, owner: &mut binding::host::Session, row: u32) -> bool {
        let mut request = 0;
        let mut answer = 0;
        loop {
            request = owner.gs_next(0, self.len.into(), self.excluded.into(),
                self.fell.into(), request, answer).unwrap();
            if request <= 1 { return request == 1; }
            let (col, fb, _) = self.terms().nth((request >> 2) as usize).unwrap();
            let required = if request & 3 == 3 { fb.unwrap() } else { col };
            answer = u32::from(required.has(row));
        }
    }
''')
    s = s.replace('    live: bool,\n', '')
    s = replace(s, '/// Whether a hold lends slices', '/// The live hold', '')
    s = replace(s, '#[derive(Default)]\npub(crate) struct Holds', 'impl Holds {', '''
#[allow(unused_imports, dead_code)]
mod binding {
    include!(env!("HOLD_BINDINGS"));
}

#[derive(Default)]
pub(crate) struct Holds {
    stack: RefCell<Vec<Hold>>,
    owner: RefCell<Option<binding::host::Session>>,
}

''')
    s = body(s, 'acquire', '''
        let mut stack = self.stack.borrow_mut();
        let mut session = self.owner.borrow_mut();
        let owner = session.get_or_insert_with(|| {
            let mut s = binding::host::Session::new(1).unwrap();
            s.create(0).unwrap();
            s
        });
        let mut columns = [0u32; TERMS + FILTERS];
        let terms = &mut columns[..usize::from(shape.len)];
        for (id, &ptr) in terms.iter_mut().zip(&shape.columns) {
            // Every term belongs to this fixed column array. Send only its index.
            *id = ((ptr.addr() - shape.store.addr()) / std::mem::size_of::<Column>())
                .try_into().unwrap();
        }
        let mut effect = owner.gs_acquire(0, row, mutable, check, terms,
            shape.excluded.into(), shape.fell.into()).unwrap();
        loop {
            let slot = effect as u32;
            let command = (effect >> 32) as u32;
            match command & 7 {
                0 => {
                    assert_eq!(stack.len(), slot as usize);
                    stack.push(Hold { row, mutable, at, shape: *shape,
                        via: via.map_or(std::ptr::null(), |c| c as *const Column) });
                    return Ok(slot);
                }
                1 => {
                    let h = &stack[slot as usize];
                    return Err(Conflict { at: h.at, mutable: h.mutable, query: h.row == ROWS,
                        whole: h.row == ROWS && h.shape.len == 0, via: h.via });
                }
                2 | 3 => {
                    let prior = &stack[slot as usize];
                    let probe = || if command & 7 == 2 {
                        shape.probe(owner, prior.row)
                    } else {
                        prior.shape.probe(owner, row)
                    };
                    let hit = std::panic::catch_unwind(std::panic::AssertUnwindSafe(probe))
                        .unwrap_or_else(|error| {
                            owner.gs_release(0, stack.len() as u32).unwrap();
                            std::panic::resume_unwind(error)
                        });
                    effect = owner.gs_resume(0, slot, command >> 3, 1 + u32::from(hit)).unwrap();
                }
                _ => panic!("hold request refused"),
            }
        }''')
    s = body(s, 'release', '''
        let len = self.owner.borrow_mut().as_mut().unwrap().gs_release(0, slot).unwrap();
        assert_ne!(len, u32::MAX);
        self.stack.borrow_mut().truncate(len as usize);
        len == 0''')
    s = body(s, 'is_empty', '''
        self.owner.borrow_mut().as_mut().is_none_or(|s| s.gs_empty(0).unwrap())''')
    return body(s, 'writer', '''
        let mut session = self.owner.borrow_mut();
        let owner = session.as_mut()?;
        let stack = self.stack.borrow();
        let mut before = u32::MAX;
        loop {
            let result = owner.gs_writer(0, index, before).unwrap();
            before = result as u32;
            match result >> 32 {
                0 => return Some(stack[before as usize].at),
                4 => {
                    let held = &stack[before as usize];
                    if held.shape.probe(owner, index) { return Some(held.at); }
                }
                5 => return None,
                _ => panic!("invalid writer reply"),
            }
        }''')
