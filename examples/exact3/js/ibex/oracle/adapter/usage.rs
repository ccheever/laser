impl BudgetUsage {
    fn words(&self) -> [u64; 5] {
        [
            self.calls,
            self.request_bytes,
            self.response_bytes,
            self.bytes_out,
            self.in_flight as u64,
        ]
    }
    fn load(&mut self, w: [u64; 5]) {
        [
            self.calls,
            self.request_bytes,
            self.response_bytes,
            self.bytes_out,
        ] = w[..4].try_into().unwrap();
        self.in_flight = w[4] as u32;
    }
}
impl BudgetDebit {
    fn words(&self) -> [u64; 5] {
        [
            self.calls,
            self.request_bytes,
            self.response_bytes,
            self.bytes_out,
            self.hold_concurrency as u64,
        ]
    }
}
