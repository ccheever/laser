    pub fn called(&mut self, epoch: u64, ticket: Ticket, reply: Reply) -> bool {
        let Some((capability, seen)) = self.books.held.get(&ticket) else {
            return false;
        };
        let live = self.books.outstanding.contains(&ticket);
        #[cfg(test)]
        let live = live || self.seed == Some(crate::calls_tests::Seed::AppliesLate);
        let info = &seen.capability;
        match resident_k::ses_called(epoch, ticket, info.generation, info.ticket,
            resident_k::ses_resident_is_call(seen.method.as_bytes()).unwrap(),
            self.dispatched_calls.contains(&ticket), live, self.books.retired.contains(&ticket),
            self.saved_calls.contains_key(&ticket)).unwrap() {
            1 => {
                self.land(ticket, capability.clone(), reply);
                true
            }
            2 => {
                self.saved_calls.insert(ticket, reply);
                false
            }
            0 => false,
            _ => unreachable!(),
        }
    }
