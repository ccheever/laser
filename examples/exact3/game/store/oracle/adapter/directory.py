"""Marshal table ids. Only the kind's address book holds raw pointers."""

DECLARATIONS = '''
#[allow(unused_imports, dead_code)]
mod directory {
    include!(env!("SLOT_BINDINGS"));
}

#[derive(Default)]
pub(crate) struct Slots(Option<RefCell<directory::host::Session>>);

impl Slots {
    fn owner(&mut self) -> &mut directory::host::Session {
        self.0.get_or_insert_with(|| {
            let mut session = directory::host::Session::new(1).unwrap();
            session.create(0).unwrap();
            RefCell::new(session)
        }).get_mut()
    }

    pub(crate) fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |s| s.borrow_mut().gs_len(0).unwrap() as usize)
    }

    pub(crate) fn is_empty(&self) -> bool { self.len() == 0 }

    pub(crate) fn present(&self) -> usize {
        self.0.as_ref().map_or(0, |s| s.borrow_mut().gs_present(0).unwrap() as usize)
    }

    pub(crate) fn resize(&mut self, n: usize) {
        if n == 0 && self.0.is_none() { return; }
        assert!(self.owner().gs_resize(0, n.try_into().unwrap()).unwrap(),
                "invalid store page table resize");
    }

    pub(crate) fn put(&self, page: usize, slot: Slot) {
        assert!(!slot.ptr.is_null());
        let mut owner = self.0.as_ref().unwrap().borrow_mut();
        assert!(owner.gs_put(0, page.try_into().unwrap(), slot.id).unwrap());
    }

    fn id(&self, page: usize) -> u32 {
        self.0.as_ref().map_or(u32::MAX, |s| {
            s.borrow_mut().gs_at(0, page.try_into().unwrap_or(u32::MAX)).unwrap()
        })
    }

    fn snapshot(&self, kind: &Kind) -> Self {
        let len = self.len();
        let mut copy = Self::default();
        if len == 0 { return copy; }
        let mut small = [0; 64];
        let mut large;
        let ids = if len <= small.len() {
            &mut small[..len]
        } else {
            large = vec![0; len];
            &mut large[..]
        };
        assert!(self.0.as_ref().unwrap().borrow_mut().gs_export(0, ids).unwrap());
        assert!(copy.owner().gs_install(0, ids).unwrap());
        // Until retention succeeds, copy holds only unpublished ids.
        kind.retain(ids);
        copy
    }
}
'''


def directory(s, replace, body):
    s = s.replace('pub(crate) slots: Vec<Cell<Slot>>,', 'pub(crate) slots: Slots,')
    s = s.replace('slots: Vec::new(),', 'slots: Slots::default(),')
    s = body(s, 'slot', '''
        let id = self.slots.id(page);
        if id == u32::MAX { return Slot::NONE; }
        let ptr = self.kind.slab.borrow().blocks[id as usize];
        assert!(!ptr.is_null());
        Slot { ptr, id }''')
    s = s.replace('self.slots.iter().map(|slot| slot.get().ptr)',
                  '(0..self.slots.len()).map(|i| self.slot(i).ptr)')
    s = s.replace('table.slots.reserve_exact(max_pages);', 'table.slots.resize(max_pages);')
    s = body(s, 'clone', '''
        Table { kind: self.kind.clone(), slots: self.slots.snapshot(&self.kind) }''')
    s = s.replace('''        let slots = self.slots.iter();
        slots.for_each(|slot| self.kind.release(slot.get()));''', '''        for i in 0..self.slots.len() {
            self.kind.release(self.slot(i));
        }''')
    assert 'self.slots.iter' not in s
    return s + DECLARATIONS


def directory_users(src, replace):
    for name in ('column.rs', 'staged.rs'):
        path = src/name
        text = path.read_text().replace(', Cell::new(Slot::NONE))', ')')
        text = text.replace('.slots[page].get()', '.slot(page)')
        text = text.replace('.slots[page].set(', '.slots.put(page, ')
        text = text.replace('.slots.get_unchecked(page).get()', '.slot(page)')
        text = text.replace('.slots\n            .get_unchecked(page)\n            .get()', '.slot(page)')
        if name == 'staged.rs':
            text = text.replace('use std::cell::Cell;\n', '').replace('{Kind, Slot, Table}', '{Kind, Table}')
        path.write_text(text)
    path = src/'column/codec.rs'
    path.write_text(replace(path.read_text(), '        let allocated_pages = self',
                            '        #[cfg(debug_assertions)]', '''
        let allocated_pages = self.table.slots.present();
'''))
    path = src/'paged.rs'
    text = path.read_text().replace('table.slots.push(Cell::new(kind.alloc(work)));',
                                    'table.slots.resize(1);\n        table.slots.put(0, kind.alloc(work));')
    path.write_text(text.replace('table.slots[0].set(copied);', 'table.slots.put(0, copied);'))
