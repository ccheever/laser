fn owner_code(p: &[u32]) -> u32 {
    text(k::ct_checks_owners, p, "", "", "", "").0
}
fn owner_ops(p: &[u32]) -> Vec<u8> {
    crate::ck::ask(k::ct_checks_owners, p, &[], "", "", &[]).1
}
fn owner_kind(owner: &Owner) -> u32 {
    match owner {
        Owner::Root => 0,
        Owner::Instance => 1,
        Owner::Arm { .. } => 2,
    }
}
fn owner_scopes(c: &Component, ct: &ComponentTypes, types: &Types) -> (ArmScopes, bool) {
    let mut scopes = ArmScopes::new();
    let complete = collect_owner_scopes(
        &c.view,
        &types.component_scope(c, ct),
        &types.shapes,
        &mut scopes,
    );
    (scopes, complete)
}
pub(super) fn owned_scopes(
    c: &Component,
    ct: &ComponentTypes,
    types: &Types,
    owners: &[Owner],
) -> ArmScopes {
    let mut p = vec![0];
    p.extend(owners.iter().map(owner_kind));
    if owner_code(&p) == 0 {
        return ArmScopes::new();
    }
    owner_scopes(c, ct, types).0
}

pub(super) fn infer_owned_state_initializers(
    c: &Component,
    ct: &mut ComponentTypes,
    types: &Types,
    owners: Option<&[Owner]>,
) -> Result<(), TypeError> {
    let owners = owners.unwrap_or_default();
    let mut p = vec![1];
    p.extend(owners.iter().map(owner_kind));
    if owner_code(&p) == 0 {
        return Ok(());
    }
    let (scopes, complete) = owner_scopes(c, ct, types);
    let arm = |owner: &Owner| match owner {
        Owner::Arm { tag, arm } => scopes.get(&(*tag, *arm)),
        _ => None,
    };
    let mut p = vec![
        2,
        complete as u32,
        c.derives.len() as u32,
        c.resources.len() as u32,
        c.mutations.len() as u32,
        c.props.len() as u32,
        c.injects.len() as u32,
        c.states.len() as u32,
    ];
    for owner in owners {
        p.extend([owner_kind(owner), arm(owner).is_some() as u32])
    }
    let mut base = Scope {
        paginated: crate::pages::indices(c),
        ..Default::default()
    };
    let mut frame = vec![];
    let mut slot = 0;
    let mut errors = Vec::new();
    for op in owner_ops(&p) {
        let i = frame.len();
        match op {
            b'd' => frame.push((
                c.derives[i].name.clone(),
                Ref::Derive(i as u32),
                ct.derives[i].clone(),
            )),
            b'r' => {
                let j = i - c.derives.len();
                frame.push((
                    c.resources[j].name.clone(),
                    Ref::Resource(j as u32),
                    ct.resources[j].clone(),
                ))
            }
            b'm' => {
                let j = i - c.derives.len() - c.resources.len();
                frame.push((
                    c.mutations[j].name.clone(),
                    Ref::Mutation(j as u32),
                    Ty::Option(Box::new(ct.mutations[j].clone())),
                ))
            }
            b'p' => frame.push((
                c.props[i].name.clone(),
                Ref::Prop(i as u32),
                ct.props[i].clone(),
            )),
            b'i' => frame.push((
                c.injects[i - c.props.len()].name.clone(),
                Ref::Prop(i as u32),
                ct.props[i].clone(),
            )),
            b'|' => base.push(std::mem::take(&mut frame)),
            b'!' => {
                let state = &c.states[slot];
                let (_, message) = text(k::ct_checks_owners, &[3], &state.name, "", "", "");
                return Err(TypeError {
                    id: "type-row-slot",
                    span: state.span,
                    message,
                });
            }
            b'I' | b'R' => {
                let mut scope = base.clone();
                if op == b'R' {
                    let frames = &arm(&owners[slot]).unwrap().frames;
                    let mut p = vec![6];
                    p.extend(frames.iter().map(|f| f.region as u32));
                    for (f, step) in frames.iter().zip(owner_ops(&p)) {
                        if step == b'+' {
                            scope.frames.push(f.clone())
                        }
                    }
                }
                let fault = crate::component::initializer_scope(c, slot, &scope, &types.shapes);
                let result = match owner_code(&[5, fault.is_some() as u32]) {
                    1 => crate::component::state_type(&c.states[slot], &scope, &types.shapes),
                    _ => Err(fault.unwrap()),
                };
                match result {
                    Ok(t) => {
                        ct.slots[slot] = t;
                        errors.push(None)
                    }
                    Err(e) => errors.push(Some(e)),
                }
            }
            b'B' => {
                base.push_name_at(
                    1,
                    (
                        c.states[slot].name.clone(),
                        Ref::Slot(slot as u32),
                        ct.slots[slot].clone(),
                    ),
                );
                slot += 1
            }
            _ => unreachable!(),
        }
    }
    let mut replies = vec![4];
    replies.extend(errors.iter().map(|x| x.is_some() as u32));
    match owner_code(&replies) {
        0 => Ok(()),
        i => Err(errors[i as usize - 1].take().unwrap()),
    }
}
