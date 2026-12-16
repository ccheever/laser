#[derive(Default)]
struct Zeroes {
    keys: ZeroKeys,
}
struct ZeroKeys(RefCell<zero_abi::host::Session>);
impl Default for ZeroKeys {
    fn default() -> Self {
        let mut owner = zero_abi::host::Session::new(1).unwrap();
        owner.create(0).unwrap();
        Self(RefCell::new(owner))
    }
}
impl ZeroKeys {
    fn send(&self, op: u32, rank: u32, key: &str, dst: &mut [u8]) -> u64 {
        let result = self
            .0
            .borrow_mut()
            .send(0, op, rank, key.as_bytes(), dst)
            .unwrap();
        assert_ne!(result, u64::MAX);
        result
    }
    fn len(&self) -> usize {
        self.send(6, 0, "", &mut []) as usize
    }
    fn snapshot(&self) -> Vec<String> {
        (0..self.len() as u32)
            .map(|rank| {
                let len = self.send(7, rank, "", &mut []) - 1;
                let mut bytes = vec![0; len as usize];
                assert_eq!(self.send(7, rank, "", &mut bytes), len + 1);
                String::from_utf8(bytes).unwrap()
            })
            .collect()
    }
    #[cfg(test)]
    fn clone(&self) -> Vec<String> {
        self.snapshot()
    }
}
impl Zeroes {
    fn arm(&mut self) {
        self.keys.send(0, 0, "", &mut []);
    }
    fn disarm(&mut self) {
        self.keys.send(1, 0, "", &mut []);
    }
    fn rollback(&mut self) {
        self.keys.send(2, 0, "", &mut []);
    }
    fn insert(&mut self, key: &str) {
        self.keys.send(3, 0, key, &mut []);
    }
    fn remove(&mut self, key: &str) {
        self.keys.send(4, 0, key, &mut []);
    }
    fn contains(&self, key: &str) -> bool {
        self.keys.send(5, 0, key, &mut []) != 0
    }
    fn take(&mut self) -> Vec<String> {
        let keys = self.keys.snapshot();
        self.keys.send(8, 0, "", &mut []);
        keys
    }
}
