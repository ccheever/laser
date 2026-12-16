// The linked lowerer can supply arbitrary function pointers. The only
// Rust table is this flat registry, in the order of the K loan ids.
pub(super) type StepCallback =
    fn(&mut exact_core_eval::Frame<'_>, &super::Step) -> Result<(), super::Trap>;

impl Port {
    fn body_send(&self, op: u32, kind: u64, index: usize, count: usize,
                 page: &[u64]) -> Result<(), String> {
        let mut msg = [0; 10];
        msg[..3].copy_from_slice(&[kind, index as u64, count as u64]);
        match self.0.borrow_mut().send(0, op, &[], page, &mut msg).unwrap() {
            0 => Ok(()),
            6 => Err("AllocationRefused".into()),
            _ => Err("InvalidPlan".into()),
        }
    }

    pub(super) fn bodies(&self, kind: u64, count: usize) -> Result<(), String> {
        self.body_send(177, kind, count, 0, &[])
    }

    pub(super) fn body(&self, kind: u64, id: usize, steps: &[super::Step],
                       callbacks: &mut Vec<StepCallback>, first: usize) -> Result<(), String> {
        self.body_send(178, kind, id, steps.len(), &[])?;
        let mut page = [0; 48];
        for chunk in steps.chunks(24) {
            for (dst, step) in page.chunks_exact_mut(2).zip(chunk) {
                dst.copy_from_slice(&[step.pc as u64, step.operand]);
            }
            self.body_send(179, kind, callbacks.len()-first, 0, &page[..2*chunk.len()])?;
            callbacks.extend(chunk.iter().map(|step| step.run));
        }
        Ok(())
    }
}

impl super::State {
    fn read_body(&self, kind: u64, id: u32) -> Option<Vec<super::Step>> {
        let port = self.session_port.as_ref()?;
        let mut result = Vec::new();
        loop {
            let mut msg = [0; 10];
            msg[..3].copy_from_slice(&[kind, id.into(), result.len() as u64]);
            assert_eq!(port.call(180, &mut msg), 0);
            let total = msg[0].checked_sub(1)? as usize;
            if result.is_empty() {
                result.reserve_exact(total);
            }
            let start = msg[1] as usize;
            let n = (total-result.len()).min(4);
            for (pair, run) in msg[2..].chunks_exact(2).zip(&self.step_callbacks[start..start+n]) {
                result.push(super::Step {
                    run: *run, pc: pair[0] as usize, operand: pair[1],
                });
            }
            if total == result.len() { return Some(result); }
        }
    }

    pub(super) fn action_body(&self, id: super::ActionsId) -> Vec<super::Step> {
        self.read_body(1, id.0).expect("mounted action")
    }

    pub(super) fn executable_body(&self, id: u32) -> Option<Rc<[super::Step]>> {
        self.read_body(0, id).map(Into::into)
    }
}
