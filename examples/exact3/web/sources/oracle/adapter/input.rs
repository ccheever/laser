fn strings<'a>(items: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let mut data = vec![];
    let mut offsets = vec![0];
    for s in items {
        data.extend_from_slice(s.as_bytes());
        offsets.push(u32::try_from(data.len()).unwrap());
    }
    (data, offsets)
}

struct Types {
    rows: Vec<u32>,
    fields: Vec<u32>,
    names: Vec<u8>,
    offsets: Vec<u32>,
}
impl Types {
    fn new(plan: &Plan) -> Self {
        let rows = plan
            .types
            .iter()
            .enumerate()
            .flat_map(|(i, t)| {
                [
                    t.kind as u32,
                    t.elem.map_or(u32::MAX, |e| e.0),
                    t.fields.start,
                    t.fields.len,
                    plan.list_maximum(TypesId(u32::try_from(i).unwrap()))
                        .map_or(0, |v| v.get()),
                ]
            })
            .collect();
        let fields = plan.fields.iter().map(|f| f.ty.0).collect();
        let (names, offsets) = strings(plan.fields.iter().map(|f| plan.str(f.name)));
        Self {
            rows,
            fields,
            names,
            offsets,
        }
    }
}
