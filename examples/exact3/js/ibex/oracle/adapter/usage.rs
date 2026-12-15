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
        self.in_flight = u32::try_from(w[4]).expect("K saturated in-flight count");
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
impl LiveSessionState {
    fn transition(&mut self, event: u32, policy: &ResolvedPolicy) -> u32 {
        let mut words = [self.session_epoch, self.turn_id, self.revoked as u64];
        let action = crate::k::ibx_epoch(&mut words, event).unwrap();
        self.session_epoch = words[0];
        self.turn_id = words[1];
        self.revoked = words[2] != 0;
        match action {
            1 => {
                for acc in self
                    .app_accounts
                    .values_mut()
                    .chain(self.pkg_accounts.values_mut())
                {
                    acc.reset_cumulative();
                }
            }
            2 | 3 => {
                if action == 2 {
                    self.session_grant = policy.policy().app.clone();
                }
                self.app_accounts.clear();
                self.pkg_accounts.clear();
            }
            _ => unreachable!(),
        }
        action
    }
}
