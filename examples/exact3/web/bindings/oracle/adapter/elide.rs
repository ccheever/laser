fn row_flags(plan: &Plan, scope: &Scope, development: bool, fast: bool) -> u32 {
    plan.facts.tx_split as u32
        | ((plan.facts.release_single_session as u32) << 1)
        | ((development as u32) << 2)
        | ((fast as u32) << 3)
        | ((scope.enclosing_kept.is_some() as u32) << 4)
        | ((plan.facts.binding_graph.get() as u32) << 5)
        | ((scope.flat as u32) << 6)
}

fn ask(op: u32, flags: u32, scope: &Scope, key: &str) -> u32 {
    crate::web_k::web_bindings_row_action(
        op,
        flags,
        scope
            .enclosing_kept
            .as_deref()
            .unwrap_or_default()
            .as_bytes(),
        key.as_bytes(),
    )
    .unwrap()
}

pub(crate) fn is_proven_o1_scalar_leaf(plan: &Plan, code: Code) -> bool {
    let kinds = plan
        .slots
        .iter()
        .map(|s| plan.type_(s.ty).kind as u8)
        .collect::<Vec<_>>();
    crate::web_k::web_bindings_scalar_leaf(plan.code(code), &kinds).unwrap()
}

pub(crate) fn elide_value_binding(
    plan: &Plan,
    code: Code,
    scope: &Scope,
    development: bool,
) -> Result<bool, String> {
    let flags = row_flags(plan, scope, development, false);
    match ask(2, flags, scope, "") {
        0 => return Ok(false),
        2 => {
            let inputs = crate::bindings::inputs(plan, vec![code], scope)?;
            let normalized = RowPlan::new(0, plan, scope, inputs, Vec::new(), development);
            if normalized.0[4] != 0 {
                return Ok(true);
            }
        }
        3 => {}
        _ => unreachable!(),
    }
    Ok(is_proven_o1_scalar_leaf(plan, code))
}

pub(crate) fn passive_lists(plan: &Plan) -> bool {
    let flags = ((plan.facts.release_single_session as u32) << 1)
        | ((plan.facts.derive_cache.get() as u32) << 11)
        | ((plan.mutations.is_empty() as u32) << 12)
        | ((plan.router.is_some() as u32) << 13);
    if crate::web_k::web_bindings_row_action(6, flags, &[], &[]).unwrap() == 0 {
        return false;
    }
    *plan.facts.passive_lists.get_or_init(|| {
        let (flags, kinds, owned, nodes, regions, bindings) = list_rows(plan);
        crate::web_k::web_bindings_passive(
            flags, &plan.code, &kinds, &owned, &nodes, &regions, &bindings,
        )
        .unwrap()
    })
}

pub(crate) fn enter_row(
    plan: &Plan,
    id: usize,
    shaped: bool,
    scope: &Scope,
    development: bool,
) -> Result<(Option<RowPlan>, Option<Scope>), String> {
    let mut flags = row_flags(plan, scope, development, false) | ((shaped as u32) << 8);
    if ask(3, flags, scope, "") == 0 {
        return Ok((None, None));
    }
    if passive_lists(plan) {
        flags |= 512;
        for (_, r) in plan.regions_at(Some(exact_plan::NodesId(id as u32)), None) {
            flags |= ((r.kind == exact_plan::RegionKind::Each) as u32) << 10;
        }
    }
    if ask(4, flags, scope, "") == 0 {
        return Ok((None, None));
    }
    let rp = crate::bindings::row_plan(plan, id, scope, development)?;
    let next = (rp.0[3] != 0).then(|| {
        let mut inner = scope.clone();
        inner.enclosing_kept = Some(String::from_utf8(rp.1.clone()).unwrap());
        inner
    });
    Ok((Some(rp), next))
}

pub(crate) fn row_with(
    plan: &Plan,
    id: usize,
    scope: &Scope,
    rp: RowPlan,
    row: String,
    census: &mut crate::census::Census,
) -> Result<String, String> {
    let flags = row_flags(plan, scope, false, rp.0[2] != 0) | (rp.0[4] << 7);
    let action = ask(5, flags, scope, "");
    if action == 0 {
        return Ok(row);
    }
    assert_eq!(rp.0[0] as usize, id);
    let slots = rp.2;
    let mut version = String::from_utf8(rp.1).unwrap();
    let mut body = row;
    let mut env = String::new();
    if action == 7 {
        if !slots.is_empty() {
            version = census.view_functions.read(plan, scope, &version);
            env = crate::shapes::capture(plan, scope);
        }
        body = census.view_functions.callback(plan, scope, &body);
    }
    let mut dst = vec![0; version.len() + body.len() + env.len() + 128];
    loop {
        let n = crate::web_k::web_bindings_row(
            id as u64,
            scope.flat,
            &slots,
            version.as_bytes(),
            body.as_bytes(),
            env.as_bytes(),
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            dst.resize(crate::web_k::next_capacity(dst.len()).expect("binding output exceeds K slice length"), 0);
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        return Ok(String::from_utf8(dst).unwrap());
    }
}
