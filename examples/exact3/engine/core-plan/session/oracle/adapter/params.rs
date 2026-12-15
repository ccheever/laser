// Type table projection used by the shared core-eval value reader.
struct ParamSchema {
    rows: Vec<u32>,
    fields: Vec<u32>,
    names: Vec<u8>,
}

impl ParamSchema {
    fn new(plan: &exact_plan::Plan) -> Self {
        use exact_plan::TypeKind::*;
        let mut rows = Vec::new();
        let mut fields = Vec::new();
        let mut names = Vec::new();
        for (i, row) in plan.types.iter().enumerate() {
            let tag = match row.kind {
                Number => 0,
                Bool => 1,
                String => 2,
                Unit => 4,
                Option => 5,
                Record => 13,
                List => 14,
            };
            rows.extend([tag, row.elem.map_or(u32::MAX, |id| id.0),
                u32::try_from(fields.len() / 2).unwrap(), row.fields.len,
                plan.list_maxima.get(i).map_or(0, |m| m.maximum)]);
            for id in row.fields.iter() {
                let field = plan.field(id);
                fields.extend([field.ty.0, u32::try_from(names.len()).unwrap()]);
                let key = plan.str(field.name);
                names.extend(u32::try_from(key.len()).unwrap().to_le_bytes());
                names.extend(key.as_bytes());
            }
        }
        Self { rows, fields, names }
    }
}
