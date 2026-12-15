use exact_plan::{FetchesRow, Plan, TypeKind, TypesId};

pub fn table(p: &Plan) -> Vec<u8> {
    let mut b = vec![];
    for (i, ty) in p.types.iter().enumerate() {
        match ty.kind {
            TypeKind::Unit => b.push(0),
            TypeKind::Bool => b.push(1),
            TypeKind::Number => b.push(2),
            TypeKind::String if ty.fields.is_empty() => b.push(3),
            TypeKind::Option | TypeKind::List => {
                let maximum = p.list_maximum(TypesId(i as u32));
                b.push(if ty.kind == TypeKind::Option {
                    8
                } else if maximum.is_some() {
                    14
                } else {
                    4
                });
                b.extend(ty.elem.map_or(u32::MAX, |x| x.0).to_le_bytes());
                if let Some(m) = maximum {
                    b.extend(m.get().to_le_bytes());
                }
            }
            TypeKind::Record | TypeKind::String => {
                // Missing ranges and names use wire sentinels. K diagnoses
                // them only if a shape query reaches the affected row.
                let start = ty.fields.start as usize;
                let Some(columns) = p.fields.get(start..start + ty.fields.len as usize) else {
                    b.push(15);
                    continue;
                };
                b.push(if ty.kind == TypeKind::String { 13 } else { 5 });
                b.extend(ty.fields.len.to_le_bytes());
                for field in columns {
                    b.extend(field.ty.0.to_le_bytes());
                    let Some(k) = p.strings.get(field.name.0 as usize) else {
                        b.extend(u32::MAX.to_le_bytes());
                        continue;
                    };
                    b.extend((k.len() as u32).to_le_bytes());
                    b.extend(k.as_bytes());
                }
            }
        }
    }
    b
}

pub fn source(p: &Plan, row: &FetchesRow, ty: TypesId) -> Vec<u8> {
    let mut b = vec![(p.str(row.body) == "graphql") as u8];
    b.extend(ty.0.to_le_bytes());
    for s in [
        p.str(p.sources[row.source.0 as usize].name),
        p.str(row.pointer),
        p.types.get(ty.0 as usize).map_or("", |t| p.str(t.name)),
    ] {
        b.extend((s.len() as u32).to_le_bytes());
        b.extend(s.as_bytes());
    }
    b.extend(table(p));
    b
}
