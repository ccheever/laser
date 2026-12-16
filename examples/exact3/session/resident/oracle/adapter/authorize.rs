    fn authorize(&self, claimed: &CapabilityInfo) -> Result<&E::Capability, Verdict> {
        #[cfg(test)]
        use tests::AuthorizationStep;
        #[cfg(test)]
        self.count_authorization(AuthorizationStep::Held);
        let held = self.books.held.get(&claimed.ticket);
        let claim = resident_info(claimed);
        let info = held.map(|(_, seen)| resident_info(&seen.capability));
        let initial = resident_k::ses_resident_holder(&claim, info.is_some(), &info.unwrap_or_default()).unwrap();
        #[cfg(test)]
        if matches!(initial, 0 | 6) {
            self.count_authorization(AuthorizationStep::Compare);
        }
        if initial == 0 { return Ok(&held.unwrap().0); }
        let archived_ticket = || {
            #[cfg(test)]
            self.count_authorization(AuthorizationStep::Archive);
            self.abandoned.has_ram_ticket(claimed.ticket)
        };
        #[cfg(test)]
        if self.generation_seed == Some(tests::GenerationSeed::LookupArchiveTwice) {
            std::hint::black_box(archived_ticket());
        }
        let ram = if archived_ticket() {
            #[cfg(test)]
            self.count_authorization(AuthorizationStep::ArchivedGeneration);
            self.abandoned.get_ram(claimed.ticket, claimed.generation).map(|r| resident_info(&r.capability))
        } else { None };
        let r = ram.unwrap_or_default();
        let evicted = resident_k::ses_resident_holder(&claim, ram.is_some(), &r).unwrap() != 0
            && self.abandoned.is_evicted_holder(claimed);
        let code = resident_k::ses_resident_refusal(initial, &claim, ram.is_some(), &r, evicted).unwrap();
        Err(Verdict::ALL[code as usize])
    }

    fn offer_current(&mut self, legacy: &CapabilityInfo) {
        let ticket = legacy.ticket;
        let Some((_, work)) = self.books.held.get(&ticket) else { return };
        if resident_k::ses_resident_offer(&resident_info(legacy), &resident_info(&work.capability),
            self.books.outstanding.contains(&ticket), self.books.is_call(&ticket),
            self.legacy_reoffered.contains(&ticket)).unwrap() {
            self.legacy_reoffered.insert(ticket);
            self.legacy_offers.insert(ticket);
        }
    }
