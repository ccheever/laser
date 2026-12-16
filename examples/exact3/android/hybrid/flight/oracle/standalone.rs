// Only the isolated flight target uses the reference session's Vec.
impl Session {
    #[cfg(any(exact_back_fence, not(target_os = "android")))]
    fn publish_visits(&mut self, visits: &[u64]) {
        self.snapshot_back_popped.resize(visits.len(), 0);
        let mut out = self.snapshot_back_popped.as_mut_slice();
        let mut input = visits;
        loop {
            let n = input.len().min(u32::MAX as usize);
            let (visits, rest) = input.split_at(n);
            let (dst, tail) = out.split_at_mut(n);
            let mut count = [0];
            let need = k::ah_popped_publish(&mut count, dst, visits).unwrap();
            assert_eq!(need, 0);
            assert_eq!(count[0] as usize, n);
            if rest.is_empty() {
                break;
            }
            input = rest;
            out = tail;
        }
    }
}
