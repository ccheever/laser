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
                let Some(elem) = ty.elem else {
                    b.push(16);
                    continue;
                };
                let maximum = p.list_maximum(TypesId(u32::try_from(i).unwrap()));
                b.push(if ty.kind == TypeKind::Option {
                    8
                } else if maximum.is_some() {
                    14
                } else {
                    4
                });
                b.extend(elem.0.to_le_bytes());
                if let (TypeKind::List, Some(m)) = (ty.kind, maximum) {
                    b.extend(m.get().to_le_bytes());
                }
            }
            TypeKind::Record | TypeKind::String => {
                // Missing ranges and names use wire sentinels. K diagnoses
                // them only if a shape query reaches the affected row.
                let start = ty.fields.start as usize;
                let end = start + ty.fields.len as usize;
                let strings = ty.kind == TypeKind::String;
                if !strings && end > p.fields.len() {
                    b.push(15);
                    continue;
                }
                b.push(if strings { 13 } else { 5 });
                // For an enum, .any() can stop before a malformed field.
                // Keep the first bad entry after the valid prefix.
                let stop = end.min(p.fields.len().max(start) + 1);
                b.extend(u32::try_from(stop - start).unwrap().to_le_bytes());
                for i in start..stop {
                    if let Some(field) = p.fields.get(i) {
                        b.extend(field.ty.0.to_le_bytes());
                        if !strings && p.strings.get(field.name.0 as usize).is_none() {
                            b.extend(u32::MAX.to_le_bytes());
                        } else {
                            string(&mut b, p, field.name.0);
                        }
                    } else {
                        b.extend(0u32.to_le_bytes());
                        absent(&mut b, p.fields.len(), u32::try_from(i).unwrap(), false);
                    }
                }
            }
        }
    }
    b
}

// Invalid UTF-8 cannot collide with a Rust string. Retain failed
// lookups until K reaches them in source evaluation order.
fn absent(b: &mut Vec<u8>, len: usize, index: u32, string: bool) {
    b.extend(9u32.to_le_bytes());
    b.push(if string { 254 } else { 255 });
    b.extend(u32::try_from(len).unwrap().to_le_bytes());
    b.extend(index.to_le_bytes());
}
fn string(b: &mut Vec<u8>, p: &Plan, id: u32) {
    if let Some(s) = p.strings.get(id as usize) {
        b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        b.extend(s.as_bytes());
    } else {
        absent(b, p.strings.len(), id, true);
    }
}

pub fn source(p: &Plan, row: &FetchesRow, ty: TypesId) -> Vec<u8> {
    let mut b = ty.0.to_le_bytes().to_vec();
    string(&mut b, p, row.body.0);
    if let Some(source) = p.sources.get(row.source.0 as usize) {
        string(&mut b, p, source.name.0);
    } else {
        absent(&mut b, p.sources.len(), row.source.0, false);
    }
    string(&mut b, p, row.pointer.0);
    if let Some(t) = p.types.get(ty.0 as usize) {
        string(&mut b, p, t.name.0);
    } else {
        b.extend(0u32.to_le_bytes());
    }
    b.extend(table(p));
    b
}
