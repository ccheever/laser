pub(super) fn publish_drop(node: u32, props: &Properties, sides: &mut Sides, preview: [u32; 3]) {
    let mut p = packet::Packet::new(Default::default());
    let accept = p.column(props, PropId::DropAccept);
    let reject = p.column(props, PropId::DropReject);
    if p.overflow {
        return;
    }
    let mut bytes = vec![0; p.pool.len().saturating_mul(2).min(u32::MAX as usize)];
    let mut a = [0; 6];
    if !matches!(
        ce_native_abi::ce_native_publish_drop(
            &p.pool, accept, reject, &preview, &mut a, &mut bytes
        ),
        Ok(0)
    ) {
        return;
    }
    if a[0] != 0 {
        bytes.truncate(a[5] as usize);
        insert(
            sides,
            exact_scene::DropTarget::new(node, a[1], a[2], a[3], a[4]),
            String::from_utf8(bytes).unwrap(),
        );
    }
}

pub(super) fn local_drop(
    props: &Properties,
    wire: &str,
    event: exact_plan::EventKind,
) -> Option<exact_plan::Value> {
    use exact_plan::{EventKind, Value};
    let mut p = packet::Packet::new(Default::default());
    let accept = p.column(props, PropId::DropAccept);
    let reject = p.column(props, PropId::DropReject);
    p.check().ok()?;
    let tag = match event {
        EventKind::Dragleave => 1,
        EventKind::Drop => 2,
        _ => 0,
    };
    let mut a = [0u64; 11];
    if ce_native_abi::ce_native_local_drop(&p.pool, accept, reject, wire.as_bytes(), tag, &mut a)
        .ok()?
        != 0
    {
        return None;
    }
    let kind = &wire[..a[9] as usize];
    let data = &wire[(a[10] >> 32) as usize..];
    let items = (0..(a[10] as u32))
        .map(|_| Value::record(vec![Value::Number(0.), Value::str(kind), Value::str(data)]))
        .collect();
    let num = |i: usize| Value::Number(f64::from_bits(a[i]));
    Some(Value::record(vec![
        num(0),
        num(1),
        Value::list(vec![]),
        Value::Bool(a[3] != 0),
        Value::Bool(a[4] != 0),
        Value::Bool(a[5] != 0),
        Value::Bool(a[6] != 0),
        num(7),
        num(8),
        Value::list(vec![Value::str(kind)]),
        Value::list(items),
    ]))
}

pub(super) fn publish_drag_offer(
    node: u32,
    props: &Properties,
    sides: &mut Sides,
    plan: &exact_core_plan::PlanRef,
    site: Site,
) -> Result<(), String> {
    let mut p = packet::Packet::new(Default::default());
    let mut a = [0; 10];
    a[0] = (props.flag(PropId::Draggable as u16) == Some(true)) as u32;
    for (i, key) in [
        PropId::TransferText,
        PropId::TransferHtml,
        PropId::TransferType,
        PropId::TransferData,
        PropId::TransferFiles,
        PropId::TransferPictures,
        PropId::TransferNames,
        PropId::LiftBackground,
    ]
    .into_iter()
    .enumerate()
    {
        a[i + 1] = p.column(props, key);
    }
    p.check()?;
    a[9] = (site.declaration == exact_core_plan::lists::VIEW) as u32;
    let mut handlers = vec![];
    if a[9] == 0 {
        for id in plan
            .node(exact_plan::NodesId(site.declaration))
            .handlers
            .iter()
        {
            handlers.push(match plan.handler(id).event {
                exact_plan::EventKind::Dragstart => 1,
                exact_plan::EventKind::Dragend => 2,
                _ => 0,
            });
        }
    }
    let pixel = |key: PropId| {
        let (tag, raw) = match props.carried().as_ref().and_then(|c| c.get(key as u16)) {
            Some(Value::Int(n)) => (2, *n as u64),
            Some(Value::Float(bits)) => (3, *bits),
            _ => (0, 0),
        };
        ce_native_abi::ce_native_pixel(tag, raw)
            .map(f32::from_bits)
            .map_err(|e| format!("{e:?}"))
    };
    let mut dst = [0; 14];
    let mut bytes = vec![0; p.pool.len().saturating_mul(6).min(u32::MAX as usize)];
    let s = ce_native_abi::ce_native_publish_drag_offer(
        &a,
        &p.pool,
        &handlers,
        pixel(PropId::LiftInset)?,
        pixel(PropId::LiftRadius)?,
        &mut dst,
        &mut bytes,
    )
    .map_err(|e| format!("{e:?}"))?;
    if s != 0 {
        return Err(packet::CAPACITY.into());
    }
    if dst[0] != 0 {
        bytes.truncate(dst[13] as usize);
        let row = exact_scene::DragOffer::new(
            node,
            dst[1],
            dst[2],
            dst[3],
            dst[4],
            dst[5],
            dst[6],
            dst[7],
            dst[8],
            dst[9],
            f32::from_bits(dst[10]),
            f32::from_bits(dst[11]),
            dst[12],
        );
        insert(sides, row, String::from_utf8(bytes).unwrap());
    }
    Ok(())
}

pub(super) fn needs_dialogs(plan: &exact_plan::Plan) -> bool {
    let mut p = packet::Packet::new(Default::default());
    let mut rows = Vec::new();
    for b in plan.bindings.iter() {
        let prop = (b.kind == exact_plan::BindingKind::Prop) as u32;
        let mut values = Vec::new();
        let closed = exact_core_plan::closed_words(plan, &b, |s| values.push(p.text(s)));
        rows.extend([prop, b.id as u32, closed as u32, 0]);
        for h in values {
            rows.extend([prop, b.id as u32, 1, h]);
        }
    }
    !p.overflow
        && matches!(
            ce_native_abi::ce_native_needs_dialogs(&rows, &p.pool),
            Ok(1)
        )
}
