pub(super) fn height_release_allowed<const DATA: bool, const SELECT: u32>(
    session: &exact_core_plan::Session<DATA, SELECT>,
    handle: exact_core::SlotId,
) -> bool {
    use exact_core::{SlotId, scene_delta::{StringProperty, columns::{Kind, Value}}, style_ir::StyleValue};
    let reader = session.reader();
    let first = reader.get(handle);
    let columns = first.as_ref().and_then(|r| r.properties.carried());
    let field = columns.as_ref().and_then(|c| c.get(exact_schema::PropId::HeightDragFor as u16));
    let (kind, name) = match field {
        Some(Value::Str(s)) => (Kind::Str, s.with_str(|s| s.as_bytes().to_vec())),
        Some(Value::Bool(_)) => (Kind::Bool, vec![]),
        Some(Value::Int(_)) => (Kind::Int, vec![]),
        Some(Value::Float(_)) => (Kind::Float, vec![]),
        None => (Kind::Str, vec![]),
    };
    let key = |id: SlotId| u64::from(id.generation) << 32 | u64::from(id.slot);
    let mut rows = vec![];
    reader.ancestor(handle, |slot| {
        let row = reader.get(slot);
        let layout = row.as_ref().and_then(|r| r.layout);
        let parent = layout.and_then(|l| l.parent);
        let disabled = row.as_ref().and_then(|r| r.properties.flag(exact_schema::PropId::Disabled as u16));
        let id = row.as_ref().and_then(|r| r.properties.string(StringProperty::Id));
        let style = session.core().computed_style(slot);
        let (tag, raw) = match style.as_ref().map(|s| &s.height) {
            Some(StyleValue::Length(u)) => (1, *u as u32),
            Some(StyleValue::Points(v)) => (2, *v),
            _ => (0, 0),
        };
        let mut data = vec![key(slot), row.is_some() as u64, layout.is_some() as u64,
            layout.map_or(0, |l| l.display as u64), disabled.unwrap_or_default() as u64,
            parent.is_some() as u64, parent.map_or(0, key), style.is_some_and(|s|s.border_box) as u64,
            tag, raw as u64];
        if let Some(id) = id { id.with_str(|s| data.extend(s.bytes().map(u64::from))); }
        rows.push(data);
        false
    });
    let ok=stock_height(session,handle);
    crate::input::ce_trace(format!("height\t{}\t{}\t{}\t{}\t{name:?}\t{rows:?}\t{ok}",
        first.is_some(),field.is_some(),kind as u8,key(handle)));
    ok
}
