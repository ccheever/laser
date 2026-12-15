impl Input {
    pub(crate) fn admit(
        &mut self,
        tick: Tick,
        fold: bool,
        queued: &mut Vec<QueuedArgs>,
    ) -> Option<QueuedArgs> {
        let bytes = self.event_frame(false);
        let mut rows = vec![0; bytes.len() * 2 + 16];
        let mut order = vec![0; bytes.len() / 6 + 2];
        let mut dst = vec![0; bytes.len() * 4 + 64];
        let result = crate::events::gc_input_admit(
            &bytes,
            tick.0,
            fold,
            self.event_fault(),
            queued.len().try_into().unwrap(),
            self.cleared(),
            &mut rows,
            &mut order,
            &mut dst,
        )
        .unwrap();
        assert_eq!(result.status, 0, "admit {result:?}");
        let mut r = Reader::new(&dst[..result.length as usize]);
        self.tick = tick;
        self.pending.held = Vec::decode(&mut r).unwrap();
        *self.presses_mut() = Vec::decode(&mut r).unwrap();
        self.pending.contacts = Vec::decode(&mut r).unwrap();
        self.anchors.primary = Vec::decode(&mut r).unwrap();
        #[cfg(exact_game_two_contacts)]
        {
            self.anchors.slots = Vec::decode(&mut r).unwrap();
        }
        #[cfg(not(exact_game_two_contacts))]
        assert_eq!(r.u32().unwrap(), 0);
        for edges in [&mut self.pressed, &mut self.released] {
            edges.clear();
            for _ in 0..r.len().unwrap() {
                edges.push((
                    Player::decode(&mut r).unwrap(),
                    String::decode(&mut r).unwrap(),
                ));
            }
        }
        self.pointers.clear();
        for _ in 0..r.len().unwrap() {
            self.pointers.push(Contact {
                player: Player::decode(&mut r).unwrap(),
                pointer: Pointer::decode(&mut r).unwrap(),
            });
        }
        #[cfg(exact_game_two_contacts)]
        {
            self.contact_events.clear();
            for _ in 0..r.len().unwrap() {
                self.contact_events.push((
                    Player::decode(&mut r).unwrap(),
                    ContactSlot::decode(&mut r).unwrap(),
                    Pointer::decode(&mut r).unwrap(),
                ));
            }
        }
        #[cfg(not(exact_game_two_contacts))]
        assert_eq!(r.u32().unwrap(), 0);
        self.messages = Vec::decode(&mut r).unwrap();
        self.pending.queue = Vec::decode(&mut r).unwrap();
        r.finish().unwrap();
        self.consumed.get_mut().clear();
        #[cfg(debug_assertions)]
        {
            self.fold_visits += result.visits as usize;
        }
        queued.drain(..result.arguments as usize).next_back()
    }
}
