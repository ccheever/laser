use exact_plan::Value;
use exact_core::scene_delta::{columns::{Kind, Value as Column}, Text};

fn lend_text<T>(s: Option<&Text>, read: impl FnOnce(&[u8]) -> T) -> T {
    match s {
        Some(text) => text.with_str(|s| read(s.as_bytes())),
        None => read(&[]),
    }
}

fn column(value: &Column) -> (Kind, Option<&Text>) {
    match value {
        Column::Str(s) => (Kind::Str, Some(s)),
        Column::Bool(_) => (Kind::Bool, None),
        Column::Int(_) => (Kind::Int, None),
        Column::Float(_) => (Kind::Float, None),
    }
}

pub(super) fn height_release_allowed<const DATA: bool, const SELECT: u32>(
    session: &exact_core_plan::Session<DATA, SELECT>,
    handle: exact_core::SlotId,
) -> bool {
    use exact_core::{SlotId, scene_delta::StringProperty, style_ir::StyleValue};
    let reader = session.reader();
    let first = reader.get(handle);
    let columns = first.as_ref().and_then(|r| r.properties.carried());
    let field = columns.as_ref().and_then(|c| c.get(exact_schema::PropId::HeightDragFor as u16));
    let (kind, name) = field.map(column).unwrap_or((Kind::Str, None));
    let key = |id: SlotId| u64::from(id.generation) << 32 | u64::from(id.slot);
    let mut state = [0; 6];
    let mut op = input_k::ce_input_height_release_allowed(first.is_some(), field.is_some(),
        kind as u32, lend_text(name, |b| b.len() as u64), key(handle), &mut state).unwrap();
    loop {
        let slot = SlotId { slot: state[1] as u32, generation: (state[1] >> 32) as u32 };
        match op {
            0 | 1 => return op == 1,
            2 | 4 => {
                let row = reader.get(slot);
                let layout = row.as_ref().and_then(|r| r.layout);
                let parent = layout.and_then(|l| l.parent);
                let disabled = row.as_ref().and_then(|r| r.properties.flag(exact_schema::PropId::Disabled as u16));
                let id = row.as_ref().and_then(|r| r.properties.string(StringProperty::Id));
                let at = state[5] as usize;
                let part = |b: &[u8]| at..b.len().min(at.saturating_add(4096));
                op = lend_text(name, |n| lend_text(id.as_ref(), |i| {
                    input_k::ce_input_height_row(row.is_some(), layout.is_some(),
                        layout.map_or(0, |l| l.display as u32), disabled.unwrap_or_default(),
                        parent.is_some(), parent.map_or(0, key), i.len() as u64,
                        &n[part(n)], &i[part(i)], &mut state).unwrap()
                }));
            }
            3 => {
                let style = session.core().computed_style(slot);
                let (tag, raw) = match style.as_ref().map(|s| &s.height) {
                    Some(StyleValue::Length(u)) => (1, *u as u32),
                    Some(StyleValue::Points(v)) => (2, *v),
                    _ => (0, 0),
                };
                return input_k::ce_input_height_style(style.is_some_and(|s| s.border_box), tag, raw).unwrap();
            }
            _ => unreachable!(),
        }
    }
}

pub(super) fn parse_core_gesture_commit(
    kind: exact_scene::NativeEvent,
    value: &str,
) -> Option<(exact_plan::EventKind, Vec<Value>)> {
    let mut a=[0u64;13];
    let packed=input_k::ce_parse_core_gesture_commit(kind as u32,cfg!(exact_host_appkit),value.len() as u64,value.as_bytes().chunks(256).next().unwrap_or_default(),&mut a).unwrap();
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
