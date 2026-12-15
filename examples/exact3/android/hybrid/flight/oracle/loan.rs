impl FlightState {
    fn loan(self) -> [u64; 13] {
        let mut s = [0; 13];
        if let Self::InFlight {
            flight_seq,
            session,
            revision,
            generation,
            whole,
            theme_only,
        } = self
        {
            s[..7].copy_from_slice(&[
                1,
                flight_seq,
                session,
                revision,
                generation as u64,
                whole as u64,
                theme_only as u64,
            ]);
        }
        s
    }
}
impl Session {
    fn loan(&self) -> [u64; 13] {
        let mut s = self.flight.loan();
        s[7..12].copy_from_slice(&[
            self.next_flight_seq,
            self.pending_theme_refresh as u64,
            self.need_whole_delta as u64,
            self.seed_eager_ack as u64,
            self.seed_skip_encoder_reset_on_refuse as u64,
        ]);
        s
    }
    fn facts(&self, id: [u64; 4], status: u64, detail: bool) -> [u64; 13] {
        let h = self.snapshot.header;
        [
            id[0],
            id[1],
            id[2],
            id[3],
            (!self.roots.is_empty()) as u64,
            self.dialogs.pending_tail_sync as u64,
            (!self.dialogs.deferred_invokers.is_empty()) as u64,
            self.dialogs.dialog_commands_enabled as u64,
            status,
            detail as u64,
            h.session,
            h.revision,
            h.generation as u64,
        ]
    }
}
