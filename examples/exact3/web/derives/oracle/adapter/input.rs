fn unique(values: Vec<String>) -> Vec<String> {
    let mut text = Vec::new();
    let mut spans = Vec::new();
    for v in &values {
        spans.extend([text.len() as u32, v.len() as u32]);
        text.extend_from_slice(v.as_bytes());
    }
    let mut order = vec![0; values.len()];
    let n = web_derives_inputs(&text, &spans, &mut order).unwrap();
    order[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&i| values[i as usize].clone())
        .collect()
}
fn route_writes(plan: &Plan, split: bool) -> BTreeSet<u32> {
    let mut queue = crate::regions::codes(plan);
    if split {
        queue.extend(plan.timers.iter().map(|r| plan.action(r.action).body));
    }
    let walk = |batch| {
        crate::active::walk(plan, batch)
            .into_iter()
            .filter(|i| split || i.op == Opcode::StoreSlot)
            .flat_map(|i| [i.op as u32, i.args[0] as u32])
            .collect::<Vec<_>>()
    };
    let mut facts = walk(queue);
    let initial = (facts.len() / 2) as u32;
    let mut mutations = Vec::new();
    if split {
        for m in &plan.mutations {
            let start = facts.len() / 2;
            if let Some(id) = m.then {
                facts.extend(walk(vec![plan.action(id).body]));
            }
            mutations.extend([m.slot.0, start as u32, (facts.len() / 2 - start) as u32]);
        }
    }
    let mut flags = vec![0; plan.slots.len()];
    let count = web_derives_writes(&facts, &mutations, initial, &mut flags).unwrap();
    assert!(count >= 0);
    flags
        .into_iter()
        .enumerate()
        .filter_map(|(i, b)| (b == 1).then_some(i as u32))
        .collect()
}
fn disjoint(plan: &Plan, body: Code, split: bool) -> bool {
    let reads = crate::active::access(plan, body, Opcode::LoadSlot);
    let router = if split {
        plan.router.map_or(u32::MAX, |r| r.0)
    } else {
        u32::MAX
    };
    let reads = Vec::from_iter(reads);
    if !web_derives_disjoint(router, &reads, &[]).unwrap() {
        return false;
    }
    let writes = plan
        .facts
        .validation_writes
        .get_or_init(|| route_writes(plan, split));
    web_derives_disjoint(router, &reads, &Vec::from_iter(writes.iter().copied())).unwrap()
}
pub(crate) fn validator_disjoint_on_route(plan: &Plan, id: u32) -> bool {
    let d = &plan.derives[id as usize];
    !check(plan, d.body, 4, 0) && disjoint(plan, d.body, true)
}
pub(crate) fn validates(plan: &Plan, id: u32) -> bool {
    let d = &plan.derives[id as usize];
    let mut flags = d.owner.is_some() as u32
        + 2 * d.unsettled as u32
        + 4 * page_derive(plan, id as usize).is_some() as u32;
    if flags == 0 {
        if indexed_range(plan, d) {
            flags = 8 + 16 * crate::active::depends(plan, d.body) as u32;
        } else {
            let mut invariant = false;
            if plan.facts.route_arms.is_some() {
                invariant = if plan.facts.tx_split {
                    validator_disjoint_on_route(plan, id)
                } else {
                    disjoint(plan, d.body, false)
                };
                flags = 32 + 64 * plan.facts.tx_split as u32 + 128 * invariant as u32;
            }
            if !invariant {
                flags += 256 * candidate(plan, id) as u32;
            }
        }
    }
    web_derives_validates(flags).unwrap()
}

// Backing storage is borrowed by the K walk. Only K reads or mutates its
// stack and visited table. Rust supplies the plan's maximum body count.
struct BodyWalk {
    buckets: u32,
    words: Vec<u32>,
}
impl BodyWalk {
    fn new(count: usize) -> Self {
        let buckets = u32::try_from(count * 2 + 1).unwrap();
        Self {
            buckets,
            words: vec![0; 5 + 3 * buckets as usize],
        }
    }
    fn push(&mut self, body: Code) {
        loop {
            match web_derives_pending(0, self.buckets, body.offset, body.len, &mut self.words)
                .unwrap()
            {
                0 => return,
                -1 => self.words.resize(crate::leaf_updates::larger(self.words.len()).expect("K slice range exhausted"), 0),
                n => panic!("invalid body walk {n}"),
            }
        }
    }
    fn pop(&mut self) -> Option<Code> {
        match web_derives_pending(1, self.buckets, 0, 0, &mut self.words).unwrap() {
            0 => None,
            1 => Some(Code {
                offset: self.words[1],
                len: self.words[2],
            }),
            n => panic!("invalid body walk {n}"),
        }
    }
}
