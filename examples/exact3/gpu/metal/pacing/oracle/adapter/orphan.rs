    pub fn orphan(&self, claim: Claim) -> Option<(Claim, bool)> {
        let mut slot = self.shared.slot();
        match gm_detach::gm_pacing_claim(
            slot.detached.is_some(), slot.detached.as_ref().is_some_and(Result::is_ok)
        ).unwrap() {
            0 => { slot.orphan = Some(claim); None }
            1 => Some((claim, true)),
            2 => Some((claim, false)),
            _ => unreachable!(),
        }
    }
