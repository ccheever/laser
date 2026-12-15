use super::*;
use plan_semantics_k::ffi as k;
include!("projection.rs");

pub(super) fn query(p: &Plan, op: u32, id: u32, length: u64) -> u32 {
    k::plan_semantics_call(
        &sem_rows(p),
        &[],
        &[],
        &[],
        &[],
        &[],
        &[],
        &[],
        op,
        id,
        length,
        &mut [],
    )
    .unwrap()
}

pub(super) fn validate(p: &Plan, mutation: Option<u32>) -> Result<(), PlanError> {
    let mut v = Vec::<u8>::new();
    v.extend(p.router.map_or(u32::MAX, |i| i.0).to_le_bytes());
    v.extend(p.locale.map_or(u32::MAX, |i| i.0).to_le_bytes());
    v.extend(p.format.map_or(u32::MAX, |i| i.0).to_le_bytes());
    v.extend(p.snapshot_refresh.map_or(u32::MAX, |i| i.0).to_le_bytes());
    for s in core::iter::once(p.snapshot_entry.as_str()).chain(p.strings.iter()) {
        v.extend((u32::try_from(s.len()).unwrap()).to_le_bytes());
        v.extend(s.as_bytes());
    }
    let derives: Vec<_> = p
        .derives
        .iter()
        .flat_map(|r| {
            [
                r.body.offset,
                r.body.len,
                r.owner.map_or(u32::MAX, |i| i.0),
                r.unsettled as u32,
                r.ty.0,
            ]
        })
        .collect();
    let owners: Vec<_> = p
        .slots
        .iter()
        .map(|s| s.owner.map_or(u32::MAX, |i| i.0))
        .collect();
    let resources: Vec<_> = p
        .resources
        .iter()
        .flat_map(|r| [r.ty.0, r.args.start, r.args.len, r.gate.start, r.gate.len])
        .collect();
    let args: Vec<_> = p
        .args
        .iter()
        .flat_map(|a| [a.expr.offset, a.expr.len])
        .collect();
    let mut words = [0; 5];
    let tag = k::plan_semantics_call(
        &sem_rows(p),
        &v,
        &p.data,
        &p.code,
        &derives,
        &owners,
        &resources,
        &args,
        if mutation.is_some() { 6 } else { 0 },
        mutation.unwrap_or(0),
        0,
        &mut words,
    )
    .unwrap();
    outcome(tag, words)
}

pub(super) fn outcome(tag: u32, words: [u64; 5]) -> Result<(), PlanError> {
    let [table, row, field, x, y] = words;
    let table = if table == u32::MAX as u64 {
        "header"
    } else {
        table_id::name(table as u8)
    };
    let row = row as u32;
    let field = field as u32;
    use PlanError::*;
    Err(match tag {
        0 => return Ok(()),
        3 => DeriveOrder {
            row,
            dependency: x as u32,
        },
        4 => WrongEntry,
        14 => BadReference {
            table,
            row,
            field: match (table, field) {
                ("list_maxima", 1) => "count",
                ("resource_pages", 5) => "args",
                ("resource_pages", 6) => "gate",
                ("header", 1) => "router",
                ("header", 2) => "locale",
                ("header", 3) => "format",
                _ => sem_field(table, field as u8),
            },
        },
        19 => RegionArms {
            region: row,
            kind: RegionKind::from_wire(x as u8).unwrap(),
            arms: y as u32,
        },
        20 => ArmOwner { arm: row },
        21 => TimerWait { timer: row },
        22 => ZeroInterval { timer: row },
        23 => FrameTimer { timer: row },
        24 => MutationSlotOwned {
            mutation: row,
            slot: x as u32,
        },
        25 => MutationSlotType {
            mutation: row,
            slot: x as u32,
        },
        26 => FaceWeight {
            face: row,
            weight: x as u16,
        },
        27 => FaceStretch { face: row },
        28 => FaceSource { face: row },
        29 => DuplicateFace {
            family: row,
            face: x as u32,
            weight: y as u16,
            italic: field != 0,
        },
        30 => StackMembers {
            stack: row,
            members: x as u32,
        },
        31 => StackMember { member: row },
        32 => GenericStacks,
        33 => TooManyStacks(x as usize),
        34 => SiteTooDeep { table, row },
        35 => TypeCycle { ty: row },
        _ => panic!("unexpected refusal {tag}"),
    })
}

pub(super) fn source(s: ResourceSource, op: u32) -> bool {
    use ResourceSource::*;
    let (kind, flag) = match s {
        Ordinary => (0, false),
        Runner => (1, false),
        Account => (2, false),
        CredentialedFetch => (3, false),
        AccountDependent { host_owned } => (4, host_owned),
    };
    k::plan_semantics_source(op, kind, flag, &[]).unwrap() != 0
}
