extern crate active_bindings as k;
use exact_plan::Code;

fn pack(c: Code) -> u64 {
    (u64::from(c.offset) << 32) | u64::from(c.len)
}
fn unpack(n: u64) -> Code {
    Code {
        offset: (n >> 32) as u32,
        len: n as u32,
    }
}
fn narrow(n: usize) -> u32 {
    n.try_into().unwrap()
}
fn router(plan: &Plan) -> u32 {
    plan.router.map_or(0, |s| s.0 + 1)
}

fn run_walk(plan: &Plan, roots: Vec<Code>, mode: u32, op: Opcode, seeds: &[u32]) -> Vec<u64> {
    let roots: Vec<_> = roots.into_iter().map(pack).collect();
    let derives: Vec<_> = plan.derives.iter().map(|d| pack(d.body)).collect();
    let mut ranges = vec![];
    let mut ends = vec![];
    let args: Vec<_> = plan.args.iter().map(|a| pack(a.expr)).collect();
    let pages: Vec<_> = plan
        .resource_pages
        .iter()
        .flat_map(|p| {
            [
                u64::from(plan.resource(p.resource).name.0),
                pack(p.query_key_expr),
                pack(p.next_expr),
            ]
        })
        .collect();
    for row in &plan.resources {
        ranges.extend(inputs(row, &args, &pages));
        ends.push(narrow(ranges.len()));
    }
    let init: Vec<_> = if mode == 2 {
        plan.slots.iter().map(|s| pack(s.init)).collect()
    } else {
        vec![]
    };
    let mut stack = vec![0; roots.len() + seeds.len() + 16];
    let mut dst = vec![0; 64];
    loop {
        let n = k::web_active_walk(
            mode,
            op as u32,
            router(plan),
            &plan.code,
            &roots,
            &derives,
            &ranges,
            &ends,
            &init,
            seeds,
            &mut stack,
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            stack.resize(stack.len().checked_mul(2).unwrap(), 0);
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        dst.truncate(n.try_into().expect("invalid plan bytecode"));
        return dst;
    }
}

pub(crate) fn walk(plan: &Plan, pending: Vec<Code>) -> Vec<exact_plan::bytecode::Instruction> {
    run_walk(plan, pending, 0, Opcode::Return, &[])
        .chunks_exact(6)
        .map(|r| exact_plan::bytecode::Instruction {
            pc: r[0] as usize,
            op: Opcode::ALL[r[1] as usize],
            args: [r[2], r[3], r[4]],
            number: f64::from_bits(r[5]),
        })
        .collect()
}
pub(crate) fn access(plan: &Plan, code: Code, wanted: Opcode) -> BTreeSet<u32> {
    run_walk(plan, vec![code], 1, wanted, &[])
        .into_iter()
        .map(|v| v as u32)
        .collect()
}
pub(crate) fn handler_codes<'a>(
    plan: &'a Plan,
    handler: &exact_plan::HandlersRow,
) -> impl Iterator<Item = Code> + 'a {
    let args: Vec<_> = handler
        .args
        .iter()
        .map(|a| pack(plan.arg(a).expr))
        .collect();
    let mut dst = vec![0; args.len() + 1];
    let n = k::web_active_handler_codes(pack(plan.action(handler.action).body), &args, &mut dst)
        .unwrap();
    dst.truncate(n.try_into().unwrap());
    dst.into_iter().map(unpack)
}

fn inputs(row: &exact_plan::ResourcesRow, args: &[u64], pages: &[u64]) -> Vec<u64> {
    let facts = [
        row.name.0,
        row.args.start,
        row.args.len,
        row.gate.start,
        row.gate.len,
        row.each.start,
        row.each.len,
    ];
    let mut dst =
        vec![0; row.args.len as usize + row.gate.len as usize + row.each.len as usize + 2];
    let n = k::web_active_resource_inputs(&facts, args, pages, &mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    dst
}
pub(crate) fn resource_inputs<'a>(
    plan: &'a Plan,
    r: &'a exact_plan::ResourcesRow,
) -> impl Iterator<Item = Code> + 'a {
    let args: Vec<_> = plan.args.iter().map(|a| pack(a.expr)).collect();
    let pages: Vec<_> = plan
        .resource_pages
        .iter()
        .flat_map(|p| {
            [
                u64::from(plan.resource(p.resource).name.0),
                pack(p.query_key_expr),
                pack(p.next_expr),
            ]
        })
        .collect();
    inputs(r, &args, &pages).into_iter().map(unpack)
}
pub(crate) fn writable<'a>(plan: &'a Plan) -> &'a BTreeSet<u32> {
    plan.facts.writable.get_or_init(|| {
        let roots = plan
            .view_handlers()
            .map(|h| h.action)
            .chain(plan.component_use_actions.iter().map(|a| a.target))
            .chain(plan.facts.replies.actions())
            .map(|id| plan.action(id).body)
            .collect();
        run_walk(plan, roots, 1, Opcode::StoreSlot, &[])
            .into_iter()
            .map(|id| id as u32)
            .collect()
    })
}
fn loads(plan: &Plan, code: Code) -> Vec<u32> {
    run_walk(plan, vec![code], 1, Opcode::LoadSlot, &[])
        .into_iter()
        .map(|id| id as u32)
        .collect()
}
pub(crate) fn depends(plan: &Plan, code: Code) -> bool {
    k::web_active_depends(
        &loads(plan, code),
        &writable(plan).iter().copied().collect::<Vec<_>>(),
    )
    .unwrap()
}
pub(crate) fn changing_regions(plan: &Plan) -> bool {
    let handlers: Vec<_> = writable(plan).iter().copied().collect();
    let scheduled: Vec<_> = plan
        .timers
        .iter()
        .map(|timer| timer.action)
        .chain(plan.mutations.iter().filter_map(|m| m.then))
        .flat_map(|action| plan.action(action).writes.iter())
        .map(|id| plan.write(id).slot.0)
        .collect();
    let delivered: Vec<_> = plan.mutations.iter().map(|m| m.slot.0).collect();
    let special: Vec<_> = [plan.router, plan.locale, plan.format]
        .into_iter()
        .flatten()
        .map(|id| id.0)
        .collect();
    plan.regions.iter().any(|r| {
        let baked = plan.baked_path(r.parent, r.arm);
        [r.subject, r.key].into_iter().any(|code| {
            let reads = loads(plan, code);
            let fixed: Vec<_> = reads
                .iter()
                .copied()
                .filter(|&id| {
                    let slot = &plan.slots[id as usize];
                    let flags = slot.owner.is_some() as u32 | (slot.persist as u32) << 1;
                    k::web_bindings_fixed_slot(
                        id, flags, &handlers, &scheduled, &delivered, &special,
                    )
                    .unwrap()
                })
                .collect();
            k::web_active_changing_regions(baked as u32, router(plan), &reads, &fixed).unwrap()
        })
    })
}
pub(crate) fn reads_state(plan: &Plan, code: Code) -> bool {
    k::web_active_reads_state(&loads(plan, code), router(plan)).unwrap()
}

// The Rust plan supplies drawing admission and world scale. Selection of
// argument ordinals and the optional final scale belongs to draw.
fn drawing_codes<'a>(
    plan: &'a Plan<'_>,
    node: &exact_plan::NodesRow,
) -> impl Iterator<Item = Code> + 'a {
    let slot = if plan.facts.drawings.admits(plan, node) {
        0
    } else {
        -1
    };
    let scale = plan.facts.worlds.scale(plan, node);
    let args = node.surface.map(|id| plan.surfaces[id.0 as usize].args);
    let count = args.map_or(0, |a| a.len);
    let mut ids = args.into_iter().flat_map(|a| a.iter());
    (0..).map_while(move |ordinal| {
        match k::web_draw_codes(slot, count, scale.is_some(), ordinal).unwrap() {
            -1 => None,
            -2 => scale,
            i => {
                assert_eq!(i, i64::from(ordinal));
                Some(plan.surface_args[ids.next().unwrap().0 as usize].expr)
            }
        }
    })
}
