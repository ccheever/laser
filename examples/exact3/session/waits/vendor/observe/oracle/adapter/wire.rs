use exact_plan::{Plan, TypesId, Value};
pub fn width(n: usize) -> Option<u32> {
    u32::try_from(n).ok()
}
#[derive(Default)]
pub struct Columns {
    pub types: Vec<u32>,
    pub fields: Vec<u32>,
    pub slots: Vec<u32>,
    pub names: Vec<u8>,
}
impl Columns {
    pub fn read(p: &Plan) -> Option<Self> {
        width(p.types.len() * 7)?;
        width(p.fields.len() * 3)?;
        width(p.slots.len() * 4)?;
        let mut a = Self::default();
        let mut span = |id| {
            let s = p.str(id);
            let off = a.names.len();
            width(off + s.len())?;
            a.names.extend(s.as_bytes());
            Some([width(off)?, width(s.len())?])
        };
        for (i, t) in p.types.iter().enumerate() {
            let [o, n] = span(t.name)?;
            a.types.extend([
                t.kind as u32,
                t.elem.map_or(u32::MAX, |e| e.0),
                t.fields.start,
                t.fields.len,
                p.list_maximum(TypesId(width(i)?)).map_or(0, |v| v.get()),
                o,
                n,
            ]);
        }
        for f in &p.fields {
            let [o, n] = span(f.name)?;
            a.fields.extend([f.ty.0, o, n]);
        }
        for s in &p.slots {
            let [o, n] = span(s.name)?;
            a.slots.extend([s.ty.0, o, n, s.owner.is_some() as u32]);
        }
        Some(a)
    }
}
pub fn pack(v: &Value, rows: &mut Vec<u32>, text: &mut Vec<u8>) -> Option<()> {
    width(rows.len() + 3)?;
    match v {
        Value::Number(x) => rows.extend([0, x.to_bits() as u32, (x.to_bits() >> 32) as u32]),
        Value::Bool(x) => rows.extend([1, *x as u32, 0]),
        v @ exact_plan::str_value!() => {
            let s = v.text();
            width(text.len() + s.len())?;
            rows.extend([2, width(text.len())?, width(s.len())?]);
            text.extend(s.as_bytes())
        }
        Value::Unit => rows.extend([3, 0, 0]),
        Value::Option(o) => {
            rows.extend([4, o.is_some() as u32, 0]);
            if let Some(v) = o {
                pack(v, rows, text)?
            }
        }
        Value::Record(items) | Value::List(items) => {
            rows.extend([
                if matches!(v, Value::List(_)) { 5 } else { 6 },
                width(items.len())?,
                0,
            ]);
            for v in items.iter() {
                pack(v, rows, text)?
            }
        }
    }
    Some(())
}
