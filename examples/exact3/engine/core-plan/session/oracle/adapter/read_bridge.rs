        let p = &*self.plan;
        let state = self.state.as_ref();
        let changes = BTreeMap::new();
        let mut target = None;
        let mut ctx = None;
        let mut uses = Vec::new();
        let mut expr = None;
        let mut error = None;
        let mut cursor = [0; 10];
        let mut scan = [0; 3];
        let mut reply = 0;
        let link = |parent: Option<exact_plan::NodesId>, arm: Option<exact_plan::ArmsId>| {
            [parent.map_or(0, |i| i.0 as u64 + 1), arm.map_or(0, |i| i.0 as u64 + 1)]
        };
        loop {
            let input = cursor;
            let visit = scan[0] == 4;
            let request = port::native::ffi::cp_session_read_step(
                DATA, state.is_some(), resource.is_some(), mutation.is_some(),
                mutation.unwrap_or_default() as u64, p.mutations.len() as u64,
                state.map_or(0, |s| s.mutation_start as u64), slots.len() as u64,
                reply, &mut cursor, &mut scan,
            ).unwrap();
            if visit && std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K visit {input:?} {:?}", &cursor[..7]);
            }
            reply = 2;
            match request {
                0 => return Ok(false),
                1 => {
                    target = self.failed_resource(resource.unwrap()).map(|(target, _)| target);
                    if target.is_none() { reply = 1; }
                }
                2 => {
                    if state.unwrap().graph.slots.get(scan[2] as usize)
                        .is_some_and(|s| matches!(s.value, Value::Option(Some(_)))) {
                        target = Some(FailureTarget::Mutation(mutation.unwrap()));
                    } else { reply = 1; }
                }
                3 => {
                    let slot = slots[scan[1] as usize];
                    let Some(node_id) = self.node_site(slot) else { reply = 1; continue };
                    ctx = self.occurrence(slot).map(|(_, ctx)| ctx);
                    uses = self.component_use_chain(slot);
                    let node = p.node(node_id);
                    cursor = [0; 10];
                    cursor[1] = node.bindings.start as u64;
                    cursor[2] = uses.len() as u64;
                    cursor[3] = node.bindings.len as u64;
                    cursor[4..6].copy_from_slice(&link(node.parent, node.arm));
                }
                4 => {
                    let id = cursor[1] as u32;
                    cursor[6..].fill(0);
                    expr = match cursor[0] {
                        0 => None,
                        1 => {
                            let b = p.binding(exact_plan::BindingsId(id));
                            cursor[6..].copy_from_slice(&[b.kind as u64, b.id as u64,
                                exact_plan::BindingKind::Prop as u64, crate::vocab::PropId::TestId as u64]);
                            Some(b.expr)
                        }
                        2 => {
                            let n = p.node(exact_plan::NodesId(id));
                            cursor[4..6].copy_from_slice(&link(n.parent, n.arm));
                            None
                        }
                        3 => {
                            let r = p.arm(exact_plan::ArmsId(id)).region;
                            let row = p.region(r);
                            cursor[6] = p.is_component_region(r) as u64;
                            cursor[4..6].copy_from_slice(&link(row.parent, row.arm));
                            Some(row.subject)
                        }
                        4 => {
                            let u = p.component_use(exact_plan::ComponentUsesId(uses[id as usize]));
                            cursor[4..6].copy_from_slice(&link(u.parent, u.arm));
                            None
                        }
                        _ => unreachable!(),
                    };
                }
                5 => match eval_reads_failure::<DATA>(
                    p, state.unwrap(), &changes, ctx, &uses[..cursor[2] as usize], expr.unwrap(), target.unwrap(),
                ) {
                    Ok(false) => reply = 1,
                    Ok(true) => reply = 2,
                    Err(e) => { error = Some(e); reply = 3; }
                }
                6 => return Ok(true),
                7 => return Err(error.unwrap()),
                _ => panic!("read request {request}"),
            }
        }
