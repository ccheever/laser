use super::Due;
use crate::k::owner::host::Session;
use core::cell::RefCell;

pub(crate) struct Deadlines(RefCell<Session>);

impl Default for Deadlines {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Deadlines {
    pub(crate) fn new(rows: usize) -> Self {
        let mut s = Session::new(1).unwrap();
        s.create(0).unwrap();
        assert!(s.open(0, rows.try_into().unwrap()).unwrap());
        Self(RefCell::new(s))
    }
    pub(crate) fn first(&self) -> Option<(u64, Due)> {
        let mut s = self.0.borrow_mut();
        let pair = s.first_kind(0).unwrap();
        let i = usize::try_from(pair & u64::from(u32::MAX)).unwrap();
        let due = match pair >> 32 {
            0 => return None,
            1 => Due::Then(i),
            2 => Due::Queue(i),
            3 => Due::Timer(i),
            4 => Due::Poll(i),
            5 => Due::LiveTime,
            _ => unreachable!(),
        };
        Some((s.first_at(0).unwrap(), due))
    }
    pub(crate) fn set(&mut self, index: usize, key: Option<(u64, Due)>) {
        let (at, tag, id) = match key {
            None => (0, 0, 0),
            Some((at, Due::Then(i))) => (at, 1, i),
            Some((at, Due::Queue(i))) => (at, 2, i),
            Some((at, Due::Timer(i))) => (at, 3, i),
            Some((at, Due::Poll(i))) => (at, 4, i),
            Some((at, Due::LiveTime)) => (at, 5, 0),
        };
        assert!(self
            .0
            .get_mut()
            .set(
                0,
                index.try_into().unwrap(),
                at,
                tag,
                id.try_into().unwrap()
            )
            .unwrap());
    }
}
