"""Rust retains Location references. The K queue owns the diagnostics."""


def queue(s, body):
    s = s.replace('ties: RefCell<Vec<Tie>>', 'ties: RefCell<Queue>')
    s = s.replace('ties: RefCell::new(Vec::new())', 'ties: RefCell::default()')
    s = body(s, 'note_tie', '''
        let (at, winner, other, key) = tie;
        let pack = |e: crate::Entity| ((e.index as u64) << 32) | e.generation as u64;
        let mut queue = self.inner.ties.borrow_mut();
        let site = queue.locations.len().try_into().unwrap();
        queue.locations.reserve(1);
        let owner = queue.owner();
        assert!(owner.gs_note(0, site, pack(winner), pack(other), key.as_bytes()).unwrap());
        queue.locations.push(at);''')
    s = body(s, 'ties', '''
        let mut queue = self.inner.ties.borrow_mut();
        let Queue { session, locations } = &mut *queue;
        let Some(owner) = session.as_mut() else { return Vec::new() };
        let unpack = |bits: u64| crate::Entity {
            index: (bits >> 32) as u32, generation: bits as u32,
        };
        let n = owner.gs_notes(0).unwrap();
        let mut out = Vec::with_capacity(n as usize);
        for i in 0..n {
            let meta = owner.gs_header(0, i).unwrap();
            let at = locations[(meta >> 32) as usize];
            let a = unpack(owner.gs_party(0, i, false).unwrap());
            let b = unpack(owner.gs_party(0, i, true).unwrap());
            let mut key = vec![0; meta as u32 as usize];
            assert!(owner.gs_copy(0, i, &mut key).unwrap());
            out.push((at, a, b, String::from_utf8(key).unwrap()));
        }
        assert!(owner.gs_taken(0).unwrap());
        locations.clear();
        out''')
    return s + '''
#[cfg(debug_assertions)]
#[allow(unused_imports, dead_code)]
mod notes {
    include!(env!("TIE_BINDINGS"));
}
#[cfg(debug_assertions)]
#[derive(Default)]
struct Queue {
    session: Option<notes::host::Session>,
    locations: Vec<crate::At>,
}

#[cfg(debug_assertions)]
impl Work {
    pub(crate) fn read_charges(&self, slot: u32) -> [u64; 4] {
        let mut values = [0; 4];
        assert!(self.inner.ties.borrow_mut().owner().gs_load_charges(0, slot, &mut values).unwrap());
        values
    }

    pub(crate) fn write_charges(&self, slot: u32, values: &[u64; 4]) -> u32 {
        let id = self.inner.ties.borrow_mut().owner().gs_save_charges(0, slot, values).unwrap();
        assert_ne!(id, u32::MAX, "store column counter capacity exhausted");
        id
    }
}
'''
