use exact_plan::asm::Asm;
use exact_plan::builder::PlanBuilder;
use exact_plan::*;
include!("projection.rs");
include!("sample.rs");

fn literal(s: &[u8]) -> String {
    format!(
        "b\"{}\"",
        s.iter().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}

fn vector(p: &Plan) {
    replay(p, 0);
    replay(p, 7);
}
fn replay(p: &Plan, op: u32) {
    use PlanError::*;
    let mut detail = String::new();
    let (tag, row, x, y) = match p.validate_semantics() {
        Ok(()) => (0, u32::MAX, 0, 0),
        Err(TimerWait { timer }) => (21, timer, 0, 0),
        Err(ZeroInterval { timer }) => (22, timer, 0, 0),
        Err(FrameTimer { timer }) => (23, timer, 0, 0),
        Err(RegionArms { region, kind, arms }) => (19, region, kind as u32, arms),
        Err(SiteTooDeep { row, .. }) => (34, row, 0, 0),
        Err(TypeCycle { ty }) => (35, ty, 0, 0),
        Err(BadReference { table, row, field }) => {
            let (id, f): (u64, u64) = match (table, field) {
                ("list_maxima", "count") => (table_id::LIST_MAXIMA as u64, 1),
                _ => include!("fields.rs"),
            };
            detail = format!(" and dst[0]=={id} and dst[2]=={f}");
            (14, row, 0, 0)
        }
        Err(WrongEntry) => (4, u32::MAX, 0, 0),
        e => panic!("{e:?}"),
    };
    let mut text = vec![255; 16];
    for s in core::iter::once(p.snapshot_entry.as_str()).chain(p.strings.iter()) {
        text.extend((s.len() as u32).to_le_bytes());
        text.extend(s.as_bytes());
    }
    let mut body = String::new();
    let mut derives = Vec::new();
    for r in &p.derives {
        derives.extend([
            r.body.offset,
            r.body.len,
            r.owner.map_or(u32::MAX, |i| i.0),
            r.unsettled as u32,
            r.ty.0,
        ]);
    }
    body += &format!(
        "\tvar d: FixedArray[u32,{}]=fixed_new()\n",
        derives.len().max(1)
    );
    for (i, v) in derives.iter().enumerate() {
        body += &format!("\td[{i}]={v}\n");
    }
    let n = derives.len();
    let data = literal(&sem_rows(p));
    let text = literal(&text);
    let code = literal(&p.code);
    let bytes = literal(&p.data);
    println!("---\n{body}\tvar dst: FixedArray[u64,5]=fixed_new()\n\tlet z=d.as_slice().take(0)\n\tlet tag=plan_semantics_call(data: {data}, text: {text}, bytes: {bytes}, code: {code}, derives: d.as_slice().take({n}), owners: z, resources: z, args: z, op: {op}, id: 0, length: 0, edit dst: dst.as_mut_slice())\n\treturn tag=={tag} and dst[1]=={row} and dst[3]=={x} and dst[4]=={y}{detail}");
}
fn main() {
    include!("settled_case.rs");
    let mut p = sample();
    vector(&p);
    for (wait, maximum, frame, tolerance) in include!("waits.rs") {
        let mut q = p.clone();
        let r = &mut q.timers[0];
        r.wait = wait;
        r.max_ms = maximum;
        r.frame = frame;
        r.tolerance_ms = tolerance;
        if frame {
            r.interval_ms = 0;
            r.once = false;
        }
        vector(&q);
    }
    p.timers[0].interval_ms = 0;
    vector(&p);
    p.timers[0].once = true;
    vector(&p);
    p.timers[0].frame = true;
    vector(&p);
    p.timers[0].once = false;
    vector(&p);
    p.regions[0].arms.len = 0;
    vector(&p);
    let mut p = sample();
    p.nodes.to_mut()[0].parent = Some(NodesId(1));
    vector(&p);
    let mut p = sample();
    p.types[0].elem = Some(TypesId(0));
    vector(&p);
    let mut p = sample();
    p.resources[0].context = 2;
    vector(&p);
    let mut p = sample();
    p.resources[0].initial_args.len = 0;
    vector(&p);
    let mut p = sample();
    p.snapshot_entry = "entry".into();
    vector(&p);
    let mut p = sample();
    p.list_maxima = vec![ListMaximaRow { maximum: 0 }; p.types.len()];
    vector(&p);
    p.list_maxima[0].maximum = 2;
    vector(&p);
}
