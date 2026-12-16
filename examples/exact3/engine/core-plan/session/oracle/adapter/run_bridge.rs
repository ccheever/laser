// The callback is a loan from the product. Only K resolves a request
// against the loan or chooses another interpreter.
#[derive(Clone, Copy, Default)]
pub(super) struct RunProvider {
    callback: Option<crate::RunLink>,
    custom: u32,
}

impl RunProvider {
    pub(super) fn new(callback: Option<crate::RunLink>, body: crate::BodyLink) -> Self {
        let lower = !core::ptr::fn_addr_eq(body, exact_core_eval::lower as crate::BodyLink);
        let run = callback.is_some_and(|f| !core::ptr::fn_addr_eq(f, exact_core_eval::run as crate::RunLink));
        Self { callback, custom: u32::from(lower) | (u32::from(run) << 1) }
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
    params: &[super::Value], scope: &mut super::Image<'_, DATA>, extras: &mut HookOutput,
) -> Result<(), super::ActionError> {
    use super::{ActionError, Trap};
    let hook = state.action_hook.as_ref();
    let mode = |answer| native::ffi::cp_session_hook_mode(
        u32::from(hook.is_some()), id.0, answer,
        plan.slots.len() as u64, state.graph.slots.len() as u64,
    ).unwrap();
    let mut branch = mode(0);
    if branch == 1 && std::env::var("CP_MIXED_FAULT").as_deref() == Ok("skip") {
        branch = 6;
    }
    if branch == 1 {
        let present = hook.unwrap().borrow().markers(id).is_some();
        branch = mode(1 + u32::from(present));
    }
    assert!(matches!(branch as u32, 6 | 7));
    let selected = native::ffi::cp_session_action_mode(branch as u32, state.run.custom).unwrap();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K provider {} {} {selected}", branch as u32, state.run.custom);
    }
    let mut call = state.run.issue(selected);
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
                trap = state.run.loan(call)(&state.action_body(id), plan, scope).err();
                u32::from(trap.is_some())
            }
            4 => {
                let mut slots: Vec<_> = state.graph.slots.iter().take((branch >> 32) as usize)
                    .map(|cell| cell.value.clone()).collect();
                state.session_port.as_ref().unwrap().marked_snapshot(state, &mut slots);
                trap = hook.unwrap().borrow_mut().eval_marked(
                    plan, id, &state.action_body(id), scope, &slots,
                    &mut extra_writes, &mut extra_journal,
                ).err();
                u32::from(trap.is_some())
            }
            5 => return Ok(()),
            6 => return Err(ActionError::Trap(trap.unwrap())),
            7 => {
                *extras = HookOutput {writes: extra_writes, journal: extra_journal};
                return Ok(());
            }
            8 => return Err(ActionError::Trap(Trap::Malformed {pc: 0})),
            code => panic!("action request {code}"),
        };
        call = run_reply(call, status);
    }
}

#[cfg(not(exact_core_no_std))]
pub(super) fn conclude_hook(state: &super::State, op: u32) {
    let hook = state.action_hook.as_ref();
    if std::env::var("CP_HOOK_FAULT").as_deref() == Ok("skip") {
        return;
    }
    let notice = (1u64 << 32) | u64::from(op - 1);
    let notice = if notice != 0 && std::env::var("CP_HOOK_FAULT").as_deref() == Ok("reply") {
        notice ^ 3
    } else {
        notice
    };
    match notice {
        0 => (),
        0x100000001 | 0x100000002 => hook.unwrap().borrow_mut().commit_concluded(notice as u32 == 2),
        _ => panic!("invalid hook conclusion {notice}"),
    }
}

pub(super) fn validate_sends(data: bool, sends: &[exact_core_data::Send])
    -> Result<(), super::ActionError>
{
    let mut cursor = [0; 6];
    let mut request = native::ffi::cp_session_sends(data, sends.len() as u64, &mut cursor).unwrap();
    loop {
        match request {
            1 | 2 => {
                let at = cursor[2];
                let send = &sends[at as usize];
                let (arg, value) = match request {
                    1 => (0, Vec::new()),
                    _ => (cursor[5], send.args[cursor[5] as usize].to_bytes()),
                };
                request = native::ffi::cp_session_send_reply(
                    request, at, send.pc as u64, send.args.len() as u64, arg, &value, &mut cursor,
                ).unwrap();
            }
            3 => return Ok(()),
            4 => return Err(super::ActionError::Trap(super::Trap::NonFiniteSourceArgument {
                pc: Some(cursor[3] as usize), argument: cursor[5] as usize,
            })),
            _ => panic!("send validation request {request}"),
        }
    }
}
