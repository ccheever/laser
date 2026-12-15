// Retain every candidate, including shadowed and component-local slots.
// K selects the name, root kind and first matching observation.
#[derive(Default)]
pub struct Columns {
    pub types: Vec<u32>,
    pub fields: Vec<u32>,
    pub roots: Vec<u32>,
    pub names: Vec<u8>,
}
impl Columns {
    pub fn new(plan: &exact_plan::Plan) -> Self {
        let mut c = Self::default();
        for t in &plan.types {
            c.types.extend([
                t.kind as u32,
                t.elem.map_or(u32::MAX, |v| v.0),
                t.fields.start,
                t.fields.len,
                0,
                0,
                0,
            ]);
        }
        let mut span = |id| {
            let at = c.names.len();
            c.names.extend_from_slice(plan.str(id).as_bytes());
            [
                u32::try_from(at).unwrap(),
                u32::try_from(c.names.len() - at).unwrap(),
            ]
        };
        for f in &plan.fields {
            let [off, len] = span(f.name);
            c.fields.extend([f.ty.0, off, len]);
        }
        for s in &plan.slots {
            let [off, len] = span(s.name);
            c.roots
                .extend([s.ty.0, off, len, 0, s.owner.is_some() as u32]);
        }
        for d in &plan.derives {
            let [off, len] = span(d.name);
            c.roots.extend([d.ty.0, off, len, 1, 0]);
        }
        for r in &plan.resources {
            let [off, len] = span(r.name);
            c.roots.extend([r.ty.0, off, len, 2, 0]);
        }
        c
    }
}

pub fn lines(step: &[String]) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = vec![];
    let mut ends = vec![];
    for line in step {
        bytes.extend_from_slice(line.as_bytes());
        ends.push(u32::try_from(bytes.len()).unwrap());
    }
    (bytes, ends)
}

pub fn slice<'a>(step: &'a [String], ends: &[u32], span: u64) -> Option<&'a str> {
    if span == u64::MAX {
        return None;
    }
    let off = (span >> 32) as u32;
    let n = span as u32;
    let i = ends.partition_point(|&end| end < off + n);
    let at = (off - if i == 0 { 0 } else { ends[i - 1] }) as usize;
    Some(&step[i][at..at + n as usize])
}
