fn cd_text(out: &mut Vec<u8>, s: &str) {
    out.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    out.extend(s.as_bytes());
}

fn cd_shape(plan: &Plan, ty: TypesId) -> Vec<u8> {
    let t = plan.type_(ty);
    if t.kind != TypeKind::Record {
        return vec![];
    }
    let mut out = t.fields.len.to_le_bytes().to_vec();
    for i in t.fields.iter() {
        let f = plan.field(i);
        let ft = plan.type_(f.ty);
        out.push(ft.kind as u8);
        cd_text(&mut out, plan.str(f.name));
        let choices = if ft.kind == TypeKind::List {
            ft.elem.map(|e| plan.type_(e)).unwrap_or(ft)
        } else {
            ft
        };
        if choices.kind == TypeKind::String {
            out.extend(choices.fields.len.to_le_bytes());
            for c in choices.fields.iter() {
                cd_text(&mut out, plan.str(plan.field(c).name));
            }
        } else {
            out.extend(0u32.to_le_bytes());
        }
    }
    out
}

// CE_SPACE is separate from a semantic refusal. Retrying a K operation
// must leave its input state unchanged until a complete write succeeds.
fn cd_output(mut write: impl FnMut(&mut [u8]) -> Option<u32>) -> Option<Vec<u8>> {
    let mut dst=vec![0;256];
    loop {
        match write(&mut dst)? {
            0 => return None,
            4294967293 => {
                let next=dst.len().checked_mul(2)?.min(u32::MAX as usize - 4);
                if next<=dst.len() {return None;}
                dst.try_reserve_exact(next-dst.len()).ok()?;
                dst.resize(next,0);
            }
            n => {
                if n as usize>dst.len() {return None;}
                dst.truncate(n as usize);
                return Some(dst)
            }
        }
    }
}
