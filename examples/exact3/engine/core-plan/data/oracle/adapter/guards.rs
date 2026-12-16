fn guard_redirect_url(
    plan: &Plan, cur_route: &str, orig_url: &str, orig_fragment: &str, target_idx: usize,
) -> String {
    let target = &plan.routes[target_idx];
    let pattern = plan.str(target.pattern);
    let accepts = plan.route_params.iter().any(|p| p.route.0 as usize == target_idx
        && p.is_query && plan.str(p.name) == "next")
        || plan.query_params.iter().any(|p| plan.str(p.name) == "next");
    let mut bytes = vec![0; pattern.len() + 9 + 3 * (orig_url.len() + orig_fragment.len())];
    let n = ffi::cp_data_redirect_url(pattern.as_bytes(), orig_url.as_bytes(),
        orig_fragment.as_bytes(), cur_route == plan.str(target.name), accepts, &mut bytes).unwrap();
    assert_ne!(n,u32::MAX);
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}

fn eval_route_rules<const DATA: bool>(
    plan: &Plan, state: &State, changes: &BTreeMap<usize, Value>,
    settled: &BTreeSet<usize>, route_idx: usize,
) -> SingleVerdict {
    let mut scope = Image::<DATA>::new(state,changes);
    let mut rules = Vec::new();
    let mut resources = Vec::new();
    for g in &state.route_guards {
        rules.extend([g.route as u32, g.redirect_to as u32, resources.len() as u32,
            g.resources.len() as u32, g.hold_slot.map_or(u32::MAX, |s|s.0)]);
        resources.extend(g.resources.iter().map(|&r|r as u32));
    }
    let ready: Vec<_> = settled.iter().map(|&r|r as u32).collect();
    let mut start = 0;
    loop {
        let request = ffi::cp_data_guard_rule(&rules,&resources,&ready,route_idx as u32,
            start,state.run.is_some()).unwrap();
        match request as u32 {
            0 => return SingleVerdict::Allow,
            1 => return SingleVerdict::Hold,
            3 => {
                let i = (request >> 32) as usize;
                let rule = &state.route_guards[i];
                let answer = state.run.unwrap()(&rule.steps,plan,&mut scope);
                let reply = ffi::cp_data_guard_result(rule.redirect_to as u32,
                    matches!(answer,Ok(Value::Bool(true)))).unwrap();
                if reply as u32 == 2 { return SingleVerdict::Redirect((reply >> 32) as usize); }
                start = i as u32 + 1;
            }
            _ => unreachable!(),
        }
    }
}
