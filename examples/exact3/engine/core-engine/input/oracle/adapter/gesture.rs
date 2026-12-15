use exact_plan::Value;

pub(super) fn height_release_allowed<const DATA: bool, const SELECT: u32>(
    session: &exact_core_plan::Session<DATA, SELECT>,
    handle: exact_core::SlotId,
) -> bool {
    use exact_core::scene_delta::{columns::Value, StringProperty};
    use exact_core::style_ir::{Display, StyleValue};
    let reader = session.reader();
    let first = reader.get(handle);
    let columns = first.as_ref().and_then(|r| r.properties.carried());
    let (prop, name) = match columns.as_ref().and_then(|c| c.get(exact_schema::PropId::HeightDragFor as u16)) {
        None => (0, None),
        Some(Value::Str(s)) => (if s.with_str(str::is_empty) {2} else {1}, Some(s)),
        _ => (3, None)
    };
    let mut rows = Vec::new();
    reader.ancestor(handle, |slot| {
        let Some(row) = reader.get(slot) else { rows.extend([0,0,0]); return true };
        let mut flags = 1 | (u32::from(row.layout.is_some())<<1)
            | (u32::from(row.layout.is_some_and(|l| l.display == Display::None))<<2)
            | (u32::from(row.properties.flag(exact_schema::PropId::Disabled as u16)==Some(true))<<3)
            | (u32::from(row.properties.string(StringProperty::Id).as_ref()==name)<<4);
        let mut height = (0,0);
        if let Some(style) = session.core().computed_style(slot) {
            flags |= u32::from(style.border_box)<<5;
            height = match style.height {
                StyleValue::Length(u) => (1,u as u32),
                StyleValue::Points(v) => (2,v),
                _ => (0,0)
            };
        }
        rows.extend([flags,height.0,height.1]);
        false
    });
    input_k::ce_input_height_release_allowed(prop,&rows).unwrap()
}

pub(super) fn parse_core_gesture_commit(
    kind: exact_scene::NativeEvent,
    value: &str,
) -> Option<(exact_plan::EventKind, Vec<Value>)> {
    let mut a=[0u64;13];
    let packed=input_k::ce_parse_core_gesture_commit(kind as u32,cfg!(exact_host_appkit),value.as_bytes(),&mut a).unwrap();
    if packed==0 {return None}
    let code=exact_plan::EventKind::from_wire(packed as u8).unwrap();
    let n=(packed>>8) as usize;
    let fields=a[..n].iter().enumerate().map(|(i,&v)| match (n,i) {
        (13,5)=> {assert_eq!(v,1);Value::str("mouse")},
        (13,9..)=>Value::Bool(v!=0),
        _=>Value::Number(f64::from_bits(v)),
    }).collect();
    Some((code,if n==13 {vec![Value::record(fields)]} else {fields}))
}
