"""Aligned row storage stays in Rust. GsSlab owns slot metadata and reuse."""


def page(s, replace, body):
    s = s.replace('const POOL: usize = 1024;', '')
    s = replace(s, '#[derive(Default)]\nstruct Slab', '/// What a column stores', '''
#[allow(unused_imports, dead_code)]
mod slab {
    include!(env!("SLAB_BINDINGS"));
}

#[derive(Default)]
struct Slab {
    owner: Option<slab::host::Session>,
    blocks: Vec<*mut u8>,
}

impl Slab {
    fn session(&mut self) -> &mut slab::host::Session {
        self.owner.get_or_insert_with(|| {
            let mut session = slab::host::Session::new(1).unwrap();
            session.create(0).unwrap();
            session
        })
    }
}

''')
    s = body(s, 'alloc', '''
        let mut slab = self.slab.borrow_mut();
        let grant = slab.session().gs_alloc(0).unwrap();
        assert_ne!(grant, u64::MAX, "store page capacity exhausted");
        let id = grant as u32;
        let ptr = if grant >> 32 != 0 {
            work.add(Count::PagesAllocated, 1);
            // SAFETY: the checked layout is nonempty even for zero-width rows.
            let ptr = unsafe { alloc::alloc(self.layout) };
            if ptr.is_null() { alloc::handle_alloc_error(self.layout); }
            ptr
        } else {
            std::mem::replace(&mut slab.blocks[id as usize], std::ptr::null_mut())
        };
        assert!(!ptr.is_null());
        // SAFETY: only a fresh allocation or a fully retired block is granted.
        unsafe { ptr.write_bytes(0, HEAD) };
        Slot { ptr, id }''')
    s = body(s, 'retain', '''
        let mut slab = self.slab.borrow_mut();
        for slot in slots.iter().map(Cell::get) {
            if !slot.ptr.is_null() {
                assert!(slab.session().gs_retain(0, slot.id).unwrap());
            }
        }''')
    s = body(s, 'release', '''
        if slot.ptr.is_null() { return; }
        let effect = self.slab.borrow_mut().session().gs_release(0, slot.id).unwrap();
        match effect {
            1 => return,
            2 => (),
            _ => panic!("invalid store page release"),
        }
        // SAFETY: K quarantines the slot across all callbacks. A panic
        // abandons it without publishing a reusable or spare id.
        if self.drops {
            unsafe {
                for row in self.present(slot.ptr) {
                    (self.drop_row)(self.row(slot.ptr, row));
                }
            }
        }
        let mut slab = self.slab.borrow_mut();
        match slab.session().gs_finish(0, slot.id).unwrap() {
            1 => {
                let i = slot.id as usize;
                if slab.blocks.len() <= i { slab.blocks.resize(i + 1, std::ptr::null_mut()); }
                assert!(slab.blocks[i].is_null());
                slab.blocks[i] = slot.ptr;
            }
            2 => {
                // SAFETY: all destructors have returned for this last release.
                unsafe { alloc::dealloc(slot.ptr, self.layout) };
            }
            _ => panic!("invalid store page completion"),
        }''')
    s = body(s, 'shared', '''
        self.slab.borrow_mut().session().gs_shared(0, id).unwrap()''')
    return body(s, 'drop', '''
        let slab = self.slab.get_mut();
        if slab.owner.is_none() { return; }
        loop {
            let id = slab.session().gs_drain(0).unwrap();
            if id == u32::MAX { break; }
            // SAFETY: drain yields each cached block once, with no live rows.
            unsafe { alloc::dealloc(slab.blocks[id as usize], self.layout) };
        }''')
