use crate::pages_bridge::k;

fn tag(proof: Option<&Proof>) -> u32 {
    match proof {
        Some(Proof::Static) => 0,
        Some(Proof::NotCandidate) => 1,
        Some(Proof::Refused(_)) => 2,
        None => 3,
    }
}
impl RouteRecord {
    pub(crate) fn new(
        url: String,
        file: String,
        proof: Option<Proof>,
        draws: bool,
        window: bool,
        page: &crate::projection::Page,
        viewport: bool,
    ) -> Self {
        let flags = k::web_pages_record(
            proof.is_some(),
            draws,
            window,
            !page.activation.is_empty(),
            !page.shape_data.is_empty(),
            page.has_inline_script,
            !page.request_head.html.is_empty(),
            viewport,
            page.host_head.as_bytes(),
        )
        .unwrap();
        Self {
            url,
            file,
            proof,
            skip_why: match flags & 3 {
                1 => Some("route draws"),
                2 => Some("window mode"),
                _ => None,
            },
            activation_script: flags & 4 != 0,
            shape_script: flags & 8 != 0,
            fixed_script: flags & 16 != 0,
        }
    }
}

fn candidate_route(plan: &Plan, url: &str) -> Option<usize> {
    let i = plan
        .route_pattern(url)
        .or_else(|| plan.route_index().fallback())?;
    let row = &plan.routes[i];
    k::web_pages_candidate(
        plan.router.is_some(),
        true,
        row.render == RenderPolicy::Build,
        plan.str(row.pattern).as_bytes(),
        plan.str(row.pages).as_bytes(),
    )
    .unwrap()
    .then_some(i)
}
fn is_candidate(plan: &Plan, url: &str) -> bool {
    candidate_route(plan, url).is_some()
}

fn authored_name(name: &str) -> String {
    let len = k::web_pages_name(name.as_bytes()).unwrap();
    name[..usize::try_from(len).unwrap()].into()
}

fn persist_tainted_slots(plan: &Plan) -> BTreeSet<u32> {
    let mut marks: Vec<_> = plan.slots.iter().map(|s| u8::from(s.persist)).collect();
    let mut edges = Vec::new();
    for (id, s) in plan.slots.iter().enumerate() {
        for read in crate::active::access(plan, s.init, Opcode::LoadSlot) {
            edges.extend([read, id as u32]);
        }
    }
    assert!(k::web_pages_closure(&edges, &mut marks).unwrap());
    indexes(&marks)
}
fn indexes(marks: &[u8]) -> BTreeSet<u32> {
    marks
        .iter()
        .enumerate()
        .filter(|&(_, v)| *v != 0)
        .map(|(i, _)| i as u32)
        .collect()
}

// Materialize the plan edge relation. A send reaches both its mutation
// slot and the continuation. A written gate input reaches its timer action.
fn post_boot_written_slots(
    plan: &Plan,
    visible: &BTreeSet<exact_plan::NodesId>,
    persisted: &BTreeSet<u32>,
) -> BTreeSet<u32> {
    let base = plan.slots.len() as u32;
    let mut marks = vec![0; plan.slots.len() + plan.actions.len()];
    let mut seeds = vec![];
    let mut edges = vec![];
    for &site in visible {
        for id in plan.node(site).handlers.iter() {
            let h = plan.handler(id);
            seeds.extend([h.action.0, u32::from(h.event == EventKind::Navigate)]);
        }
    }
    for a in plan
        .module_events
        .iter()
        .map(|e| e.action)
        .chain(plan.tools.iter().map(|t| t.action))
        .chain(plan.sequences.iter().filter_map(|s| s.ended))
    {
        seeds.extend([a.0, 0]);
    }
    for (i, a) in plan.actions.iter().enumerate() {
        let src = base + i as u32;
        for w in a.writes.iter() {
            edges.extend([src, plan.write(w).slot.0]);
        }
        for ins in crate::active::walk(plan, vec![a.body]) {
            if ins.op == Opcode::Send {
                let m = &plan.mutations[ins.args[0] as usize];
                edges.extend([src, m.slot.0]);
                if let Some(next) = m.then {
                    edges.extend([src, base + next.0]);
                }
            }
        }
    }
    let flags: Vec<_> = plan
        .slots
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let slot = i as u32;
            u8::from(s.owner.is_some())
                | (u8::from(persisted.contains(&slot)) << 1)
                | (u8::from(plan.mutations.iter().any(|m| m.slot.0 == slot)) << 2)
                | (u8::from(plan.router == Some(SlotsId(slot))) << 3)
        })
        .collect();
    let mut timers = vec![];
    let mut reads = vec![];
    for t in &plan.timers {
        timers.extend([
            t.action.0,
            u32::from(t.gate.len == 0) | (u32::from(t.change) << 1),
        ]);
        for code in [t.gate, t.key] {
            let deps = u32::from(first_resource_read(plan, code).is_some())
                | (u32::from(first_mutation_read(plan, code).is_some()) << 1)
                | (u32::from(crate::url_inputs::reads(plan, code, false).is_some()) << 2);
            let start = reads.len() as u32;
            reads.extend(crate::active::access(plan, code, Opcode::LoadSlot));
            timers.extend([deps, start, reads.len() as u32 - start]);
        }
    }
    assert!(k::web_pages_written(&seeds, &edges, &timers, &reads, &flags, &mut marks).unwrap());
    indexes(&marks[..base as usize])
}

fn check_expr_reason(
    plan: &Plan,
    code: exact_plan::Code,
    arm: Option<exact_plan::ArmsId>,
    persisted: &BTreeSet<u32>,
    written: &BTreeSet<u32>,
    location: Option<NodeLocation>,
) -> Option<Reason> {
    let mut headers = vec![];
    let mut reads = vec![];
    let mut inputs = vec![];
    let mut slots = vec![];
    for (body, scope) in
        std::iter::once((code, arm)).chain(plan.slots.iter().map(|s| (s.init, None)))
    {
        let start = reads.len() as u32;
        reads.extend(crate::active::access(plan, body, Opcode::LoadSlot));
        let input = crate::url_inputs::reads_in(plan, body, scope, false);
        inputs.extend(input);
        headers.extend([
            first_resource_read(plan, body).map_or(0, |x| x + 1),
            first_mutation_read(plan, body).map_or(0, |x| x + 1),
            input.map_or(0, |_| inputs.len() as u32),
            start,
            reads.len() as u32,
        ]);
    }
    for (i, s) in plan.slots.iter().enumerate() {
        let id = i as u32;
        let m = plan
            .mutations
            .iter()
            .position(|m| m.slot.0 == id)
            .map_or(0, |m| m as u32 + 1);
        let flags = u32::from(s.owner.is_some())
            | (u32::from(persisted.contains(&id)) << 1)
            | (u32::from(written.contains(&id)) << 2)
            | (u32::from(plan.router == Some(SlotsId(id))) << 3);
        slots.extend([m, flags]);
    }
    let result = k::web_native_route_prove(&headers, &reads, &slots, location.is_some()).unwrap();
    let id = (result >> 32) as usize;
    let slot = || authored_name(plan.str(plan.slots[id].name));
    Some(match result as u32 {
        0 => return None,
        1 => Reason::Resource {
            resource: authored_name(plan.str(plan.resources[id - 1].name)),
        },
        2 => Reason::Mutation {
            mutation: authored_name(plan.str(plan.mutations[id - 1].name)),
        },
        6 => Reason::StateBinding {
            location: location.unwrap(),
            slot: slot(),
        },
        7 => Reason::UrlInputBinding {
            location: location.unwrap(),
            input: inputs[id - 1],
        },
        16 => Reason::Slot {
            slot: slot(),
            why: SlotReason::Owner,
        },
        17 => Reason::Slot {
            slot: slot(),
            why: SlotReason::Persist,
        },
        18 => Reason::Unproved {
            why: "dynamic region or guard state",
        },
        19 => Reason::Unproved {
            why: "dynamic region or guard url input",
        },
        254 => Reason::Unproved {
            why: "proof arena exhausted",
        },
        _ => panic!("invalid proof facts {result}"),
    })
}

fn active_timer_task(plan: &Plan, snap: &DevStyleSnapshot) -> Option<Option<String>> {
    let mut due = vec![];
    let mut change = vec![];
    let mut gate = vec![];
    for t in &plan.timers {
        due.push(t.interval_ms);
        change.push(u8::from(t.change));
        gate.push(u8::from(
            !t.change
                && (t.gate.len == 0 || matches!(snap.eval_root(t.gate), Ok(Value::Bool(true)))),
        ));
    }
    let i = k::web_pages_timer(&due, &change, &gate).unwrap();
    if i == -1 {
        return None;
    }
    Some(Some(authored_name(plan.str(plan.timers[i as usize].name))))
}

pub(crate) fn settle_reasons(
    plan: &Plan,
    map: &contract::SourceMap,
    app: &Path,
    records: Vec<RouteRecord>,
    split: &SplitOutcome,
    tab_scripted: &BTreeSet<String>,
    literal: bool,
) -> BTreeMap<String, Reason> {
    let mut assignments = Vec::new();
    let Ok((sources, ends)) = crate::pages_bridge::pack(split.shells.iter().map(|p| p.0.as_str()))
    else {
        return split
            .shells
            .iter()
            .map(|p| p.1.clone())
            .chain(records.into_iter().map(|r| r.file))
            .map(|name| {
                (
                    name,
                    Reason::Unproved {
                        why: crate::pages_bridge::WIDTH,
                    },
                )
            })
            .collect();
    };
    for record in records {
        let tab = tab_scripted.contains(&record.file);
        let fixed = k::web_pages_split(
            record.fixed_script,
            tab,
            record.activation_script,
            record.shape_script,
            split.stripped.contains(&record.file),
            literal,
        )
        .unwrap();
        let mut targets = vec![0; split.shells.len() + 1];
        let n =
            k::web_pages_destinations(record.file.as_bytes(), fixed, &sources, &ends, &mut targets)
                .unwrap();
        targets.truncate(usize::try_from(n).unwrap());
        let mut proof = record.proof;
        let skip = match record.skip_why {
            Some("route draws") => 1,
            Some("window mode") => 2,
            _ => 0,
        };
        let candidate = is_candidate(plan, &record.url);
        let mut fresh = false;
        let why = loop {
            let action = k::web_pages_settle(
                tag(proof.as_ref()),
                skip,
                candidate,
                !targets.is_empty(),
                tab,
                fresh,
            )
            .unwrap();
            let why = match action {
                0 => break None,
                1 => {
                    let Some(Proof::Refused(reason)) = proof else {
                        unreachable!()
                    };
                    break Some(reason);
                }
                2 => "tab keys helper script",
                3 => "document helper script",
                4 => "route draws",
                5 => "window mode",
                6 => {
                    assert!(!fresh);
                    proof = Some(prove(plan, map, app, &record.url, None));
                    fresh = true;
                    continue;
                }
                7 => "scalar publisher kept script",
                _ => unreachable!(),
            };
            break Some(Reason::Unproved { why });
        };
        if let Some(reason) = why {
            for target in targets {
                let name = if target == 0 {
                    &record.file
                } else {
                    &split.shells[target as usize - 1].1
                };
                assignments.push((name.clone(), reason.clone()));
            }
        }
    }
    let Ok((bytes, ends)) = crate::pages_bridge::pack(assignments.iter().map(|p| p.0.as_str()))
    else {
        return assignments
            .into_iter()
            .map(|(name, _)| {
                (
                    name,
                    Reason::Unproved {
                        why: crate::pages_bridge::WIDTH,
                    },
                )
            })
            .collect();
    };
    let mut ids = vec![0; assignments.len()];
    let n = k::web_pages_winners(&bytes, &ends, &mut ids).unwrap();
    ids[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&i| assignments[i as usize].clone())
        .collect()
}

fn first_persisted_input(plan: &Plan, persisted: &BTreeSet<u32>) -> Option<Reason> {
    let flags: Vec<_> = (0..plan.slots.len())
        .map(|i| u8::from(persisted.contains(&(i as u32))))
        .collect();
    let codes = plan
        .resources
        .iter()
        .flat_map(|r| crate::active::resource_inputs(plan, r))
        .chain(plan.timers.iter().flat_map(|t| [t.gate, t.key]));
    let reads: Vec<_> = codes
        .flat_map(|c| crate::active::access(plan, c, Opcode::LoadSlot))
        .collect();
    let id = k::web_pages_affected(&reads, &flags).unwrap();
    if id == -1 {
        return None;
    }
    Some(Reason::Slot {
        slot: authored_name(plan.str(plan.slots[id as usize].name)),
        why: SlotReason::Persist,
    })
}

fn pending_request(plan: &Plan, runner: &DevStyleSnapshot) -> Option<Reason> {
    let mut gates = vec![];
    let mut ends = vec![];
    for r in &plan.resources {
        for id in r.gate.iter() {
            gates.push(match runner.eval_root(plan.arg(id).expr) {
                Ok(Value::Bool(v)) => u8::from(v),
                _ => 2,
            });
        }
        ends.push(gates.len().try_into().unwrap());
    }
    let id = k::web_pages_pending(&ends, &gates).unwrap();
    if id == -1 {
        return None;
    }
    Some(Reason::PendingRequest {
        resource: Some(authored_name(plan.str(plan.resources[id as usize].name))),
    })
}
