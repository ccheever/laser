impl Input {
    // Bridge the Rust API's owned values and K's detached snapshot.
    fn event_frame(&self, results: bool) -> Vec<u8> {
        let w = &mut Writer::new();
        self.pending.held.encode(w);
        let buffered = &self.pending.presses;
        #[cfg(debug_assertions)]
        let buffered = self.volatile.as_ref().unwrap_or(buffered);
        buffered.encode(w);
        self.pending.contacts.encode(w);
        self.anchors.primary.encode(w);
        #[cfg(exact_game_two_contacts)]
        self.anchors.slots.encode(w);
        #[cfg(not(exact_game_two_contacts))]
        w.len(0);
        if results {
            for list in [&self.pressed, &self.released] {
                w.len(list.len());
                for (pl, name) in list {
                    pl.encode(w);
                    name.encode(w);
                }
            }
            w.len(self.pointers.len());
            for e in &self.pointers {
                e.player.encode(w);
                e.pointer.encode(w);
            }
            #[cfg(exact_game_two_contacts)]
            {
                w.len(self.contact_events.len());
                for (pl, slot, p) in &self.contact_events {
                    pl.encode(w);
                    slot.encode(w);
                    p.encode(w);
                }
            }
            #[cfg(not(exact_game_two_contacts))]
            w.len(0);
            self.messages.encode(w);
        }
        self.pending.queue.encode(w);
        w.as_bytes().to_vec()
    }

    fn event_fault(&self) -> u32 {
        #[cfg(debug_assertions)]
        if let Some(f) = self.fault {
            return f as u32 + 1;
        }
        0
    }

    fn cleared(&self) -> u64 {
        (self.pressed.len()
            + self.released.len()
            + self.pointers.len()
            + self.messages.len()
            + self.consumed.borrow().len()) as u64
    }
}
