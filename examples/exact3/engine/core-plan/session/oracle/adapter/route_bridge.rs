fn check_router(link:crate::RouteLinks,plan:&Plan,routes:&exact_core_eval::routes::Routes,value:&Value)->bool{
    let location=link.location.map_or(u32::MAX,|_|0);
    let mut last=0;
    let mut reply=false;
    loop {
        last=port::native::ffi::cp_links_route(last,location,reply).unwrap();
        reply=match last {
            0=>return false,
            1=>return true,
            2=>(link.router)(plan,routes,value),
            3=>(link.location.unwrap())(plan,routes,value),
            _=>panic!("invalid router callback {last}"),
        };
    }
}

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
            1 => check_router(state.router.unwrap(),plan, routes.unwrap(), proposed.unwrap()),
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
