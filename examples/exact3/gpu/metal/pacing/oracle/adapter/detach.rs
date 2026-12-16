    pub fn detached(&self, result: Result<(), String>, release: impl FnOnce(Claim)) {
        let mut slot = self.slot();
        let mut record = slot.record();
        let token = gm_visitors::gm_link_detached(&mut record, result.is_ok()).unwrap();
        if token != 0 {
            release(slot.orphan.take().expect("owned claim"));
        }
        slot.detached = Some(result);
        drop(slot);
        self.arrived.notify_all();
    }
