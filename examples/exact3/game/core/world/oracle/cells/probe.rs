// Expose the private encoder and cached hash in the isolated comparison.
impl crate::World {
    pub fn cell_probe<R: Resource>(&self) -> (bool, Vec<u8>, u64) {
        let slot = self.resources.slot_index::<R>();
        let present = self.resources.is_present(slot);
        assert_eq!(present, self.try_resource::<R>().is_some());
        let mut output = Writer::new();
        self.resources.encode(slot, &mut output);
        let mut scratch = Writer::new();
        let digest = self.resources.hash(slot, &mut scratch, true, &self.store);
        let check = self.resources.hash(slot, &mut scratch, false, &self.store);
        assert_eq!(digest, check);
        (present, output.as_bytes().to_vec(), digest)
    }
}
