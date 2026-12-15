use exact_game_core::PagedMap;
use std::{cell::RefCell, cmp::Ordering, io::Write};
#[derive(Clone, Copy)]
struct K(u32, &'static RefCell<Vec<u8>>);
impl PartialEq for K {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for K {}
impl Ord for K {
    fn cmp(&self, other: &Self) -> Ordering {
        self.1.borrow_mut().extend([self.0 as u8, other.0 as u8]);
        self.0.cmp(&other.0)
    }
}
impl PartialOrd for K {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl exact_game_core::data::Data for K {
    fn encode(&self, w: &mut exact_game_core::data::Writer) {
        self.0.encode(w)
    }
    fn decode(
        _: &mut exact_game_core::data::Reader,
    ) -> Result<Self, exact_game_core::data::DecodeError> {
        unreachable!()
    }
    fn shape() -> exact_game_core::data::Shape {
        u32::shape()
    }
}
fn main() {
    let log = &*Box::leak(Box::new(RefCell::new(Vec::new())));
    let mut m = PagedMap::new();
    for n in 0..=65u32 {
        if n >= 31 {
            let mut retained = m.clone();
            assert_eq!(retained.remove(&K(n / 2, log)), Some(n / 2));
            log.borrow_mut().push(255);
        }
        m.insert(K(n, log), n);
        log.borrow_mut().push(255);
    }
    std::io::stdout().write_all(&log.borrow()).unwrap();
}
