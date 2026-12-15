use exact_plan::{Plan, Value};
use exact_plan_analysis::viewport::Viewport;
use snapshot_abi::{helpers as key, viewport as vp};
include!("viewport.rs");

pub(super) fn viewport_record(
    plan: &Plan,
    ty: exact_plan::TypesId,
    viewport: Viewport,
) -> Option<Value> {
    let (kind, names, kinds) = fields_for(plan, ty);
    let mut bytes = vec![0; 5 + 32 * kinds.len()];
    let size = vp::ce_snapshot_viewport_record(
        kind,
        &names,
        &kinds,
        &viewport_bytes(viewport),
        &mut bytes,
    )
    .unwrap();
    assert!(size >= 0);
    if size == 0 {
        return None;
    }
    Some(Value::from_bytes(&bytes[..size as usize]).unwrap())
}

pub(super) fn static_resources(plan: &Plan) -> (Vec<Option<Value>>, Vec<bool>) {
    let n = plan.resources.len();
    let mut pool = Vec::with_capacity(3 * n);
    let mut candidates = Vec::with_capacity(4 * n);
    let mut handle = |opt: Option<Value>| match opt {
        None => 0,
        Some(v) => {
            pool.push(v);
            pool.len() as u32
        }
    };
    for r in &plan.resources {
        let is_vp = vp::ce_snapshot_viewport_source(plan.str(r.source).as_bytes()).unwrap();
        let display = is_vp
            .then(|| viewport_record(plan, r.ty, Viewport::default()))
            .flatten();
        let initial = Value::from_bytes(plan.bytes(r.initial)).ok();
        let fallback = exact_plan_analysis::resource_placeholder(plan, r, &[], false);
        candidates.extend([
            handle(display),
            handle(initial),
            r.placeholder.map_or(0, |id| id.0 + 1),
            handle(fallback),
        ]);
    }
    let mut selected = vec![0; n];
    let mut flags = vec![0; n];
    assert_eq!(
        key::ce_snapshot_static_resources(&candidates, &mut selected, &mut flags).unwrap(),
        0
    );
    (
        selected
            .into_iter()
            .map(|id| id.checked_sub(1).map(|i| pool[i as usize].clone()))
            .collect(),
        flags.into_iter().map(|flag| flag != 0).collect(),
    )
}

pub(super) fn row_keys_for(core: &exact_core::CoreSession, id: exact_core::SlotId) -> Vec<String> {
    let Some(row) = core.repeated_row(id) else {
        return Vec::new();
    };
    let Some(exact_core::keyed::Scalar::Utf8(address)) = row.fields().first() else {
        return Vec::new();
    };
    let mut bytes = vec![0; address.len()];
    let mut ends = vec![0; address.len() / 3];
    loop {
        match key::ce_snapshot_row_keys_for(address.as_bytes(), &mut bytes, &mut ends).unwrap() {
            -1 => bytes.resize((bytes.len() * 2).max(8), 0),
            -2 => return Vec::new(),
            count => {
                let mut start = 0;
                return ends[..count as usize]
                    .iter()
                    .map(|&end| {
                        let s = std::str::from_utf8(&bytes[start..end as usize]).unwrap();
                        start = end as usize;
                        s.to_owned()
                    })
                    .collect();
            }
        }
    }
}
