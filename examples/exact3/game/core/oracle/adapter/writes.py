"""Bridge Rust typed allocation, borrow guards and release callbacks."""
from pathlib import Path

here = Path(__file__).resolve().parent


def write_bridge(source, packed=False):
    mode = '_packed' if packed else ''
    bases = 'Vec<u64>' if packed else 'RefCell<crate::list_owner::host::Session>'
    start = source.index('        let slots = schema')
    end = source.index('        Resources {', start)
    source = source[:start] + (here / 'directory.rs').read_text() + (here / f'bases{mode}.rs').read_text() + source[end:]
    start = source.index('        exact_game_store::listed_slot(')
    end = source.index('\n    }', start)
    source = source[:start] + (here / f'index{mode}.rs').read_text() + (here / 'lookup.rs').read_text().rstrip() + source[end:]
    start = source.index('        let held = self.value.replace(value)')
    end = source.index('\n    }', start)
    source = source[:start] + (here / f'exchange{mode}.rs').read_text().rstrip() + source[end:]
    start = source.index('        if !self.written {')
    end = source.index('        let value = Rc::get_mut(value).expect(', start)
    source = source[:start] + (here / 'touch.rs').read_text() + source[end:]
    start = source.index('    #[track_caller]\n    pub fn get<R:')
    end = source.index('    /// The line that last wrote', start)
    source = source[:start] + (here / f'access{mode}.rs').read_text() + '\n' + source[end:]
    start = source.index('#[track_caller]\nfn unset<R>')
    end = source.index('/// A resource, read.', start)
    source = source[:start] + (here / 'resource_text.rs').read_text() + '\n' + source[end:]
    for old, new in [
        ('        self.slots[slot].value.borrow().is_some()', """        let _hold = self.slots[slot].value.borrow();
        self.slots[slot].stamp.get().tag != 0"""),
        ("""        w.bool(value.is_some());
        if let Some(value) = &*value {
            value.encode(w);
        }""", """        let tag = self.slots[slot].stamp.get().tag;
        w.u8(tag);
        if tag != 0 {
            value.as_ref().unwrap().encode(w);
        }"""),
        ('    value: RefCell<Value>,', '    value: RefCell<Value>,' + ('\n    holds: Cell<u64>,' if packed else '')),
        ("    value: RefMut<'w, Value>,", "    value: RefMut<'w, Value>,\n    _access: Access<'w>,"),
        ("pub struct Res<'w, R>(CellRef<'w, R>);", """pub struct Res<'w, R>(CellRef<'w, R>, #[allow(dead_code)] Access<'w>);

""" + (here / f'release{mode}.rs').read_text().rstrip()),
        ('Fault, ListId, Revision', 'Fault, Revision'),
        ('bases: Vec<(ListId, u32)>,', f'bases: {bases},' + ('' if packed else '\n    guards: RefCell<crate::guard_owner::host::Session>,')),
        ('bases: schema.resource_bases.clone(),', 'bases,' if packed else 'bases, guards,'),
        ('    mark: Cell<u64>,\n    hash: Cell<Option<u64>>,',
         '    stamp: Cell<crate::gc::GcResourceCell>,'),
        ('slot.hash.set(Some(value.digest));', 'slot.cache(value.digest);'),
        ('let memo = slot.hash.get();', 'let memo = slot.memo();'),
        ('self.slots[slot].mark.get() > since.0',
         'crate::gc::gc_resource_marked(self.slots[slot].stamp.get().revision, since.0).unwrap()'),
        ("""        if slot.content {
            (self.refuse_insert.expect("content initialisers"))(slot.name);
        }""", "        self.seal(slot, 0);"),
        ('assert!(!self.slots[slot].content, "content uses its initialiser");',
         'self.seal(&self.slots[slot], 1);'),
        ('let cell = &self.slots[slot].hash;', 'let cell = &self.slots[slot];'),
        ('let memo = cell.get();', 'let memo = cell.memo();'),
        ('cell.set(Some(result.digest));', 'cell.cache(result.digest);'),
        ('            slot.mark.set(write[1]);\n            slot.hash.set((write[2] != 0).then_some(write[3]));',
         '            slot.stamp.set(crate::gc::gc_cell_set(write[1], capture.values[i].is_some(), write[2] != 0, write[3]).unwrap());'),
    ]:
        assert source.count(old) == 1, old
        source = source.replace(old, new)
    if not packed:
        source = retained_cells(source)
    start = source.index('    /// The digest computed when content was set.')
    end = source.index('    #[cfg(debug_assertions)]', start)
    return source[:start] + (here/'seals.rs').read_text() + '\n' + source[end:]


def retained_cells(source):
    for old, new in [
        ('#[derive(Default)]\nstruct Slot {', (here/'stamp.rs').read_text() + '\nstruct Slot {'),
        ('stamp: Cell<crate::gc::GcResourceCell>,', 'stamp: Stamp,'),
        ('        let slots: Vec<Slot> = schema.resources', '''        let mut table = crate::cell_owner::host::Session::new(1).unwrap();
        table.create(0).unwrap();
        let stamps = Rc::new(RefCell::new(table));
        let slots: Vec<Slot> = schema.resources'''),
        ('                ..Slot::default()', '''                value: RefCell::new(None),
                #[cfg(debug_assertions)]
                at: Cell::new(None),
                stamp: {
                    assert!(stamps.borrow_mut().register(0).unwrap());
                    Stamp { table: stamps.clone(), slot: u32::try_from(i).unwrap() }
                },'''),
        ('self.slot.stamp.set(crate::gc::gc_cell_set(revision.0, true, false, 0).unwrap());',
         'self.slot.stamp.set(revision.0, true, false, 0);'),
        ('slot.stamp.set(crate::gc::gc_cell_set(write[1], capture.values[i].is_some(), write[2] != 0, write[3]).unwrap());',
         'slot.stamp.set(write[1], capture.values[i].is_some(), write[2] != 0, write[3]);'),
    ]:
        assert source.count(old) == 1, old
        source = source.replace(old, new)
    return source
