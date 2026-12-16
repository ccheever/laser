fn route_trial(state: &State, plan: &Plan, proposed: Option<&Value>, reset: bool) -> Result<bool, ActionError> {
    let routes = state.routes.as_ref();
    let mut previous = None;
    let mut next = None;
    let mut request = 0;
    let mut yes = false;
    loop {
        request = port::native::ffi::cp_session_route_gate(
            proposed.is_some(), routes.is_some(), state.router.is_some(), reset, request, yes,
        ).unwrap();
        yes = match request {
            1 => state.router.unwrap().admits(plan, routes.unwrap(), proposed.unwrap()),
            2 => {
                let current = &state.graph.slots[plan.router.unwrap().0 as usize].value;
                previous = routes.unwrap().router(current).map(|r| r.next);
                previous.is_some()
            }
            3 => {
                next = routes.unwrap().router(proposed.unwrap());
                next.is_some()
            }
            4 => state.session_port.as_ref().unwrap().disjoint(previous.unwrap(), next.as_ref().unwrap()),
            5 => return Ok(false),
            6 => return Ok(true),
            7 => return Err(ActionError::RouterRefused),
            code => panic!("router request {code}"),
        };
    }
}
