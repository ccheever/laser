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
    let plan_data = snapshot_types(plan);
    let viewport = viewport_bytes(Viewport::default());
    let mut bytes = vec![0; 256];
    let mut stack = vec![0; super::loan_capacity(plan.types.len(), 2)];
    for r in &plan.resources {
        let (kind, names, kinds) = fields_for(plan, r.ty);
        let mut row = [
            0,
            0,
            r.placeholder.map_or(0, |id| id.0.saturating_add(1)),
            0,
        ];
        loop {
            let result = vp::ce_snapshot_resource_value(
                &plan_data,
                r.ty.0,
                kind,
                plan.str(r.source).as_bytes(),
                &names,
                &kinds,
                &viewport,
                plan.bytes(r.initial),
                plan.bytes(r.placeholder_value),
                r.placeholder.is_some(),
                &mut bytes,
                &mut stack,
            )
            .unwrap();
            match result as u32 {
                u32::MAX => bytes.resize(super::grow_loan(bytes.len(), 0), 0),
                len => {
                    if len != 0 {
                        pool.push(Value::from_bytes(&bytes[..len as usize]).unwrap());
                        row[(result >> 32) as usize] = pool.len() as u32;
                    }
                    break;
                }
            }
        }
        candidates.extend(row);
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
    let row = core.repeated_row(id);
    let text = match row.as_ref().and_then(|r| r.fields().first()) {
        Some(exact_core::keyed::Scalar::Utf8(s)) => Some(s.as_bytes()),
        _ => None,
    };
    let address = text.unwrap_or_default();
    let mut bytes = vec![0; address.len()];
    let mut ends = vec![0; address.len() / 3];
    loop {
        match key::ce_snapshot_row_keys_for(
            row.is_some(),
            text.is_some(),
            address,
            &mut bytes,
            &mut ends,
        )
        .unwrap()
        {
            -1 => bytes.resize(super::grow_loan(bytes.len(), 0), 0),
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
