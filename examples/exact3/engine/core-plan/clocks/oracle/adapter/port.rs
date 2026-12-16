// Standalone transport for the session's timer owner and evaluator loan.
#[derive(Clone)]
pub(super) struct Port(alloc::rc::Rc<core::cell::RefCell<timer_native::host::Session>>);

impl Port {
    pub(super) fn new() -> Self {
        let mut host = timer_native::host::Session::new(1).unwrap();
        host.create(0).unwrap();
        Self(alloc::rc::Rc::new(core::cell::RefCell::new(host)))
    }

    pub(super) fn call(&self, op: u32, msg: &mut [u64]) -> u32 {
        self.0.borrow_mut().send(0, op, &[], &[], msg).unwrap()
    }
}

pub(super) fn direct(
    id: super::SlotsId,
    pending: &[(super::SlotsId, super::Value)],
) -> Option<&super::Value> {
    let ids = pending.iter().map(|(slot, _)| slot.0).collect::<Vec<_>>();
    let index = crate::clock_abi::cp_clocks_direct(id.0, &ids).unwrap();
    pending.get(index as usize).map(|(_, v)| v)
}

pub(super) fn evaluator(run: Option<crate::RunLink>) -> Option<crate::RunLink> {
    #[cfg(test)]
    if std::env::var("CP_RUN_FAULT").as_deref() == Ok("skip") {
        return None;
    }
    let reply = crate::clock_abi::cp_session_run(u32::from(run.is_some()), 4).unwrap();
    #[cfg(test)]
    let reply = if std::env::var("CP_RUN_FAULT").as_deref() == Ok("reply") {
        11
    } else {
        reply
    };
    match reply as u32 {
        11 => None,
        3 if reply >> 32 == 1 => Some(run.unwrap()),
        _ => panic!("invalid timer evaluator request"),
    }
}

include!("timer_bridge.rs");
include!("image_bridge.rs");
