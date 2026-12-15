use super::SpanKeys;
use col_boundary::spans::host::Session;
use std::cell::RefCell;

pub(crate) struct Spans(RefCell<Session>);

impl Default for Spans {
    fn default() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(RefCell::new(session))
    }
}
impl Spans {
    pub(crate) fn add(&mut self, span: &SpanKeys) {
        assert!(self
            .0
            .get_mut()
            .add(0, &span.prefix, &span.lo, &span.hi)
            .unwrap());
    }
    pub(crate) fn intersects(&self, span: &SpanKeys) -> bool {
        self.0
            .borrow_mut()
            .intersects(0, &span.prefix, &span.lo, &span.hi)
            .unwrap()
    }
    pub(super) fn contains(&self, prefix: &[u8], at: &[u8]) -> bool {
        self.0.borrow_mut().contains(0, prefix, at).unwrap()
    }
}
