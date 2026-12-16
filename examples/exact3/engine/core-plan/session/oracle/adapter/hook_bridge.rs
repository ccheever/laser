#[cfg(not(exact_core_no_std))]
impl Port {
    pub(super) fn hook_present(&self) -> bool {
        let mut msg = [0; 10];
        assert_eq!(self.call(225, &mut msg), 0);
        msg[0] != 0
    }

    pub(super) fn bind_hook(
        &self,
        state: Option<&mut super::State>,
        offered: Option<Rc<RefCell<dyn super::hooks::ActionHook>>>,
    ) {
        let mut msg = [0; 10];
        msg[0] = if offered.is_some() { 1 } else { 2 };
        assert_eq!(self.call(225, &mut msg), 0);
        if msg[1] == 0 && msg[2] == 0 { return; }
        let slot = &mut state.unwrap().action_hook;
        assert_eq!(slot.is_some(), msg[1] != 0);
        if msg[2] != 0 { *slot = Some(offered.unwrap()); }
        else { *slot = None; }
    }
}

#[cfg(not(exact_core_no_std))]
impl super::State {
    pub(super) fn hook_loan(&self) -> Option<&Rc<RefCell<dyn super::hooks::ActionHook>>> {
        let registered = self.session_port.as_ref().is_some_and(Port::hook_present);
        registered.then(|| self.action_hook.as_ref().unwrap())
    }
}
