pub(crate) fn project_types(
    full: &Expanded,
    types: &contract_types::Types,
    selected: &Expanded,
) -> Result<Option<contract_types::Types>, ()> {
    use cl_ffi::ffi as k;
    fn lifted(e: &Expanded) -> bool {
        let names: Vec<_> = e
            .root
            .resources
            .iter()
            .map(|r| u32::from(r.name.contains('#')))
            .collect();
        k::cl_components_lifted(
            &e.state_instances,
            &e.action_instances,
            &names,
            e.requests.len() as u32,
        )
        .unwrap()
    }
    if !lifted(full) && !lifted(selected) {
        return Ok(None);
    }
    use crate::components::Occurrences;
    let mut names = Occurrences::default();
    let mut spans = Occurrences::default();
    let mut rows = Vec::new();
    for site in full.instances.iter().chain(&selected.instances) {
        rows.extend([
            site.parent.unwrap_or(u32::MAX),
            names.add(site.component.as_bytes()),
            match site.span {
                Some(sp) => spans.span(sp),
                None => spans.add(&[]),
            },
        ]);
    }
    for (row, (name, span)) in rows.chunks_exact_mut(3).zip(
        names
            .resolve(false)
            .0
            .into_iter()
            .zip(spans.resolve(false).0),
    ) {
        row[1] = name;
        row[2] = span;
    }
    let (checked, chosen) = rows.split_at(3 * full.instances.len());
    let mut map = vec![0; selected.instances.len()];
    assert_eq!(
        k::cl_components_instances(checked, chosen, &mut map).unwrap(),
        0
    );
    type Row<'a> = (&'a str, Span, u32, u32);
    fn project<'a>(
        types: Vec<u32>,
        full: impl Iterator<Item = Row<'a>>,
        selected: impl Iterator<Item = Row<'a>>,
        map: &[u32],
        changed: &mut bool,
    ) -> Result<Vec<usize>, ()> {
        let mut names = Occurrences::default();
        let mut spans = Occurrences::default();
        let mut rows = Vec::new();
        let mut checked_count = 0;
        for ((name, span, inst, arity), ty) in full
            .zip(types.iter().copied())
            .inspect(|_| checked_count += 1)
            .chain(selected.map(|r| (r, 0)))
        {
            let end = k::cl_components_base(name.as_bytes()).unwrap() as usize;
            rows.extend([
                names.add(&name.as_bytes()[..end]),
                spans.span(span),
                inst,
                ty,
                arity,
            ]);
        }
        for (row, (name, span)) in rows.chunks_exact_mut(5).zip(
            names
                .resolve(false)
                .0
                .into_iter()
                .zip(spans.resolve(false).0),
        ) {
            row[0] = name;
            row[1] = span;
        }
        let (checked, chosen) = rows.split_at(5 * checked_count);
        let mut indices = vec![0; chosen.len() / 5];
        match k::cl_components_project(checked, chosen, map, &mut indices).unwrap() {
            0 => {}
            1 => return Err(()),
            3 => *changed = true,
            _ => panic!("bad projection"),
        }
        Ok(indices.into_iter().map(|n| n as usize).collect())
    }
    fn states(ex: &Expanded) -> impl Iterator<Item = Row<'_>> {
        ex.root
            .states
            .iter()
            .zip(&ex.state_instances)
            .map(|(s, &i)| (s.name.as_str(), s.span, i, u32::MAX))
    }
    fn actions(ex: &Expanded) -> impl Iterator<Item = Row<'_>> {
        ex.root
            .actions
            .iter()
            .zip(&ex.action_instances)
            .map(|(a, &i)| (a.name.as_str(), a.span, i, a.params.len() as u32))
    }
    fn resources(ex: &Expanded) -> impl Iterator<Item = Row<'_>> {
        ex.root.resources.iter().map(|r| {
            (
                r.name.as_str(),
                r.span,
                ex.requests.get(&r.name).map_or(0, |p| p.1),
                u32::MAX,
            )
        })
    }
    fn mutations(ex: &Expanded) -> impl Iterator<Item = Row<'_>> {
        ex.root.mutations.iter().map(|r| {
            (
                r.name.as_str(),
                r.span,
                ex.requests.get(&r.name).map_or(0, |p| p.1),
                u32::MAX,
            )
        })
    }
    let root = &types.components[0];
    let mut changed = false;
    let slots = project(
        type_ids(root.slots.iter().map(std::slice::from_ref)),
        states(full),
        states(selected),
        &map,
        &mut changed,
    )?;
    let acts = actions(full)
        .zip(&root.actions)
        .map(|((n, s, i, _), tys)| (n, s, i, tys.len() as u32));
    let actions = project(
        type_ids(root.actions.iter().map(Vec::as_slice)),
        acts,
        actions(selected),
        &map,
        &mut changed,
    )?;
    let resources = project(
        type_ids(root.resources.iter().map(std::slice::from_ref)),
        resources(full),
        resources(selected),
        &map,
        &mut changed,
    )?;
    let mutations = project(
        type_ids(root.mutations.iter().map(std::slice::from_ref)),
        mutations(full),
        mutations(selected),
        &map,
        &mut changed,
    )?;
    if !changed {
        return Ok(None);
    }
    let mut projected = types.clone();
    let dest = &mut projected.components[0];
    dest.slots = slots.into_iter().map(|i| root.slots[i].clone()).collect();
    dest.actions = actions
        .into_iter()
        .map(|i| root.actions[i].clone())
        .collect();
    dest.resources = resources
        .into_iter()
        .map(|i| root.resources[i].clone())
        .collect();
    dest.mutations = mutations
        .into_iter()
        .map(|i| root.mutations[i].clone())
        .collect();
    Ok(Some(projected))
}
