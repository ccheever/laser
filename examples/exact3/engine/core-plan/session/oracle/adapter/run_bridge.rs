// The callback is a loan from the product. Only K resolves a request
// against the loan or chooses another interpreter.
#[derive(Clone, Copy, Default)]
pub(super) struct RunProvider {
    callback: Option<crate::RunLink>,
}

impl RunProvider {
    pub(super) fn new(callback: Option<crate::RunLink>) -> Self {
        Self { callback }
    }

    fn issue(self, mode: u32) -> u64 {
        #[cfg(test)]
        if mode == 2 && std::env::var("CP_RUN_FAULT").as_deref() == Ok("skip") {
            return 9;
        }
        let call = native::ffi::cp_session_run(u32::from(self.callback.is_some()), mode).unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K run {mode} {call}");
        }
        #[cfg(test)]
        if mode == 6 && std::env::var("CP_RUN_FAULT").as_deref() == Ok("action") {
            return 5;
        }
        #[cfg(test)]
        if mode == 2 && std::env::var("CP_RUN_FAULT").as_deref() == Ok("reply") {
            return 9;
        }
        call
    }

    fn loan(self, call: u64) -> crate::RunLink {
        assert_eq!(call >> 32, 1);
        self.callback.expect("unknown evaluator loan")
    }

    pub(super) fn select(self, site: u32) -> Result<Option<crate::RunLink>, u32> {
        let call = self.issue(site);
        match call as u32 {
            0 => Ok(None),
            3 => Ok(Some(self.loan(call))),
            code => Err(code),
        }
    }

    pub(super) fn evaluate(self, steps: &[super::Step], plan: &super::Plan,
                           scope: &mut dyn super::Scope) -> Result<super::Value, super::Trap> {
        let call = self.issue(5);
        match call as u32 {
            3 => {
                let v = self.loan(call)(steps, plan, scope);
                match run_reply(call, u32::from(v.is_err())) as u32 {
                    5 => Ok(v.unwrap()),
                    6 => Err(v.unwrap_err()),
                    code => panic!("expression result {code}"),
                }
            }
            8 => Err(super::Trap::Malformed {pc: 0}),
            code => panic!("expression request {code}"),
        }
    }
}

fn run_reply(call: u64, reply: u32) -> u64 {
    let next = native::ffi::cp_session_run_reply(call, call as u32, reply).unwrap();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K evaluated {call} {reply} {next}");
    }
    assert_ne!(next, 0);
    next
}

#[cfg(not(exact_core_no_std))]
pub(super) fn dispatch_action<const DATA: bool>(
    plan: &super::Plan, state: &super::State, id: super::ActionsId,
    params: &[super::Value], scope: &mut super::Image<'_, DATA>,
) -> Result<(), super::ActionError> {
    use super::{ActionError, Trap};
    let hook = state.action_hook.as_ref().filter(|h| h.borrow().markers(id).is_some());
    let mut call = state.run.issue(if hook.is_some() {7} else {6});
    let mut extra_writes = Vec::new();
    let mut extra_journal = Vec::new();
    let mut trap = None;
    loop {
        let status = match call as u32 {
            1 => {
                let done = scalar_action(plan, state, id, params, &mut scope.writes);
                if done {0} else {2}
            }
            2 => {
                let done = value_action(plan, state, id, params, &mut scope.writes, &mut scope.commands);
                if done {0} else {2}
            }
            3 => {
                trap = state.run.loan(call)(&state.actions[id.0 as usize], plan, scope).err();
                u32::from(trap.is_some())
            }
            4 => {
                let mut slots: Vec<_> = state.graph.slots.iter().take(plan.slots.len())
                    .map(|cell| cell.value.clone()).collect();
                state.session_port.as_ref().unwrap().marked_snapshot(state, &mut slots);
                trap = hook.unwrap().borrow_mut().eval_marked(
                    plan, id, &state.actions[id.0 as usize], scope, &slots,
                    &mut extra_writes, &mut extra_journal,
                ).err();
                u32::from(trap.is_some())
            }
            5 => return Ok(()),
            6 => return Err(ActionError::Trap(trap.unwrap())),
            7 => {
                scope.writes.extend(extra_writes);
                scope.journal.extend(extra_journal);
                return Ok(());
            }
            8 => return Err(ActionError::Trap(Trap::Malformed {pc: 0})),
            code => panic!("action request {code}"),
        };
        call = run_reply(call, status);
    }
}
