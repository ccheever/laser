#[derive(Clone, Copy)]
pub(crate) struct Shape {
    store: *const Column,
    ids: [u32; TERMS + FILTERS],
    shape: crate::k::GsShape,
}

impl Shape {
    pub const ALL: Shape = Shape {
        store: std::ptr::null(),
        ids: [0; TERMS + FILTERS],
        shape: crate::k::GsShape {
            terms: crate::k::GsSpan { first: 0, count: 0 }, excluded: 0, fell: 0
        },
    };

    pub fn of(store: *const Column) -> Shape { Shape { store, ..Self::ALL } }

    pub fn push(&mut self, column: &Column, fallback: bool, excluded: bool) {
        let s = self.shape;
        let next = crate::k::gs_shape_push(s.terms.count, s.excluded,
            s.fell, fallback, column.fallback.is_some(), excluded).unwrap();
        assert!(next.terms.count > s.terms.count);
        let offset = std::ptr::from_ref(column).addr() - self.store.addr();
        self.ids[s.terms.count as usize] = (offset / std::mem::size_of::<Column>()).try_into().unwrap();
        self.shape = next;
    }
}
