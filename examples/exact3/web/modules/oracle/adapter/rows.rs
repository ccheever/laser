pub(crate) struct ModuleRows {
    pub types: Vec<u32>,
    pub fields: Vec<u32>,
    pub names: Vec<u8>,
    pub ends: Vec<u32>,
}
impl ModuleRows {
    pub fn new(plan: &exact_plan::Plan) -> Self {
        let types = plan
            .types
            .iter()
            .enumerate()
            .flat_map(|(i, row)| {
                [
                    row.kind as u32,
                    row.elem.map_or(u32::MAX, |e| e.0),
                    row.fields.start,
                    row.fields.len,
                    plan.list_maximum(exact_plan::TypesId(i.try_into().unwrap()))
                        .map_or(0, |n| n.get()),
                ]
            })
            .collect();
        let fields = plan.fields.iter().map(|field| field.ty.0).collect();
        let (names, ends) = crate::kw::table(plan.fields.iter().map(|field| plan.str(field.name)));
        Self {
            types,
            fields,
            names,
            ends,
        }
    }
}
