// The frame owns the session. Returning the frame to the pool drops
// the entire arena. Its keys and values never live in a host collection.
#[derive(Default)]
struct Distances(core::cell::RefCell<Option<gd_native::baselines::host::Session>>);

impl Distances {
    fn create() -> gd_native::baselines::host::Session {
        let mut s = gd_native::baselines::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        s
    }
    fn get(&self, key: &usize) -> Option<i64> {
        let mut slot = self.0.borrow_mut();
        let s = slot.get_or_insert_with(Self::create);
        let mut dst = [0];
        match s.lookup(0, *key as u64, &mut dst).unwrap() {
            1 => None,
            2 => Some(dst[0]),
            _ => panic!("invalid grid baseline loan"),
        }
    }
    fn insert(&mut self, key: usize, value: i64) {
        let s = self.0.get_mut().get_or_insert_with(Self::create);
        assert!(s.insert(0, key as u64, value).unwrap());
    }
    fn clear(&mut self) {
        self.0.get_mut().take();
    }
}
