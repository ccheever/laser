#[cfg(not(exact_core_no_std))]
impl Port {
    // At most one host registration per mounted session. The K cursor
    // issues the slot and the request, and consumes each response once.
    pub(super) fn bind_settings(&self, attached: bool) {
        #[cfg(test)]
        if std::env::var("CP_SETTINGS_FAULT").as_deref() == Ok("bind") { return; }
        let mut msg = [0; 10];
        msg[0] = u64::from(attached);
        assert_eq!(self.call(123, &mut msg), 0);
    }

    fn setting_step(&self, op: u32, rows: &[u64], mut msg: [u64; 3]) -> [u64; 3] {
        let result = self.0.borrow_mut().send(0, op, &[], rows, &mut msg).unwrap();
        assert_eq!(result, 0);
        msg
    }

    pub(super) fn restore_setting(&self, plan: &super::Plan, state: &super::State, index: usize)
        -> Option<super::Value> {
        #[cfg(test)]
        if std::env::var("CP_SETTINGS_FAULT").as_deref() == Ok("load") { return None; }
        let rows = [setting_row(plan, super::SlotsId(index as u32))];
        let [kind, slot, _] = self.setting_step(124, &rows, [1, 0, 0]);
        if state.settings.is_some() && std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K settings restore 1 {:?}", &[slot][..kind as usize]);
        }
        if kind == 0 { return None; }
        assert_eq!(kind, 1);
        let id = super::SlotsId(slot as u32);
        let value = state.settings.as_ref().unwrap().load(plan, id);
        let status = match &value {
            None => 0,
            Some(v) => {
                let check = TypeCheck::default();
                1 + u64::from(check.check(plan, 2, plan.slot(id).ty, v) == 0)
            }
        };
        let [next, _, accept] = self.setting_step(125, &rows, [1, slot, status]);
        assert_eq!(next, 0);
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K setting reply {slot} {status} {accept}");
        }
        #[cfg(test)]
        if std::env::var("CP_SETTINGS_FAULT").as_deref() == Ok("reply") { return None; }
        value.filter(|_| accept == 1)
    }

    pub(super) fn save_settings(&self, plan: &super::Plan, state: &super::State,
                               written: &[super::SlotsId]) {
        #[cfg(test)]
        if std::env::var("CP_SETTINGS_FAULT").as_deref() == Ok("save") { return; }
        let rows: Vec<_> = written.iter().map(|&id| setting_row(plan, id)).collect();
        let trace = std::env::var_os("CP_TRACE_NUMBERS").is_some();
        let mut selected = Vec::new();
        let mut request = self.setting_step(124, &rows, [2, 1, 0]);
        while request[0] != 0 {
            assert_eq!(request[0], 2);
            let slot = request[1];
            let id = super::SlotsId(slot as u32);
            state.settings.as_ref().unwrap().save(plan, id, &state.graph.slots[id.0 as usize].value);
            if trace { selected.push(slot); }
            request = self.setting_step(125, &rows, [1, slot, 0]);
            assert_eq!(request[2], 2);
        }
        if trace {
            std::eprintln!("K settings save {} {:?}", rows.len(), selected);
        }
    }
}
