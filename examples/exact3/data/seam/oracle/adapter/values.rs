use exact_plan::{FetchesRow, Plan, TypeKind, Value as V};
use serde_json::Value as Json;
pub fn le_word(b: &mut Vec<u8>, v: usize) {
    b.extend(u32::try_from(v).unwrap().to_le_bytes())
}
pub fn blob(b: &mut Vec<u8>, s: &str) {
    le_word(b, s.len());
    b.extend(s.as_bytes())
}
pub fn tape(b: &mut Vec<u8>, v: &Json) {
    match v {
        Json::Null => b.push(0),
        Json::Bool(x) => b.push(1 + *x as u8),
        Json::Number(n) => {
            b.push(3);
            b.extend(n.as_f64().unwrap().to_le_bytes())
        }
        Json::String(s) => {
            b.push(4);
            blob(b, s)
        }
        Json::Array(a) => {
            b.push(5);
            for x in a {
                tape(b, x)
            }
            b.push(7)
        }
        Json::Object(a) => {
            b.push(6);
            for (k, x) in a {
                b.push(8);
                blob(b, k);
                tape(b, x)
            }
            b.push(7)
        }
    }
}
pub fn wire_value(b: &mut Vec<u8>, v: &V, canonical: bool) {
    match v {
        V::Number(x) => {
            b.push(if canonical { 0 } else { 3 });
            b.extend(x.to_le_bytes())
        }
        V::Bool(x) => {
            if canonical {
                b.extend([1, *x as u8])
            } else {
                b.push(1 + *x as u8)
            }
        }
        V::Unit => b.push(if canonical { 3 } else { 0 }),
        V::Option(None) => b.push(if canonical { 4 } else { 0 }),
        V::Option(Some(x)) => {
            if canonical {
                b.push(5)
            }
            wire_value(b, x, canonical)
        }
        V::Record(a) | V::List(a) => {
            if canonical {
                b.push(if matches!(v, V::Record(_)) { 7 } else { 6 });
                le_word(b, a.len())
            } else {
                b.push(5)
            }
            for x in a {
                wire_value(b, x, canonical)
            }
            if !canonical {
                b.push(7)
            }
        }
        _ => {
            b.push(if canonical { 2 } else { 4 });
            blob(b, v.text())
        }
    }
}
pub fn shapes(plan: &Plan) -> Vec<u8> {
    let mut b = vec![];
    for row in &plan.types {
        match row.kind {
            TypeKind::Unit => b.push(0),
            TypeKind::Bool => b.push(1),
            TypeKind::Number => b.push(2),
            TypeKind::String => b.push(3),
            TypeKind::Option | TypeKind::List => {
                b.push(if row.kind == TypeKind::Option { 8 } else { 4 });
                le_word(&mut b, row.elem.unwrap().0 as usize)
            }
            TypeKind::Record => {
                b.push(5);
                let start = row.fields.start as usize;
                le_word(&mut b, row.fields.len as usize);
                for f in &plan.fields[start..start + row.fields.len as usize] {
                    le_word(&mut b, f.ty.0 as usize);
                    blob(&mut b, plan.str(f.name))
                }
            }
        }
    }
    b
}
pub fn request_rows(plan: &Plan, row: &FetchesRow, args: &[V]) -> (Vec<u8>, Vec<u8>) {
    let mut types = shapes(plan);
    let mut values = vec![7];
    le_word(&mut values, args.len());
    let signature = &plan.sources[row.source.0 as usize];
    types.push(5);
    le_word(&mut types, signature.params.len as usize);
    for (i, (name, _)) in plan.fetch_parts(row.params).enumerate() {
        le_word(
            &mut types,
            plan.source_params[signature.params.start as usize + i].ty.0 as usize,
        );
        blob(&mut types, name)
    }
    for arg in args {
        wire_value(&mut values, arg, true)
    }
    (types, values)
}
pub fn projection(plan: &Plan, row: &FetchesRow, ty: exact_plan::TypesId) -> Vec<u8> {
    let mut b = Vec::new();
    le_word(&mut b, ty.0 as usize);
    blob(&mut b, plan.str(row.body));
    blob(&mut b, plan.str(plan.sources[row.source.0 as usize].name));
    blob(&mut b, plan.str(row.pointer));
    blob(&mut b, "");
    b.extend(shapes(plan));
    b
}
pub fn take_word(b: &mut &[u8]) -> usize {
    let (head, tail) = b.split_at(4);
    *b = tail;
    u32::from_le_bytes(head.try_into().unwrap()) as usize
}
pub fn take_blob(b: &mut &[u8]) -> String {
    let n = take_word(b);
    let (head, tail) = b.split_at(n);
    *b = tail;
    String::from_utf8(head.to_vec()).unwrap()
}
pub fn take_value(b: &mut &[u8]) -> V {
    let tag = b[0];
    *b = &b[1..];
    match tag {
        0 => {
            let x = f64::from_le_bytes(b[..8].try_into().unwrap());
            *b = &b[8..];
            V::Number(x)
        }
        1 => {
            let x = b[0] != 0;
            *b = &b[1..];
            V::Bool(x)
        }
        2 => V::str(&take_blob(b)),
        3 => V::Unit,
        4 => V::Option(None),
        5 => V::some(take_value(b)),
        6 | 7 => {
            let items = (0..take_word(b)).map(|_| take_value(b)).collect();
            if tag == 6 {
                V::list(items)
            } else {
                V::record(items)
            }
        }
        _ => unreachable!(),
    }
}

pub fn plan_value(b: &mut Vec<u8>, v: &V) {
    match v {
        V::Number(n) => {
            le_word(b, 0);
            b.extend(n.to_le_bytes())
        }
        V::Bool(x) => {
            le_word(b, 1);
            le_word(b, *x as usize)
        }
        V::Unit => le_word(b, 4),
        V::Option(o) => {
            if let Some(x) = o {
                plan_value(b, x)
            }
            le_word(b, 5);
            le_word(b, o.is_some() as usize)
        }
        V::List(a) | V::Record(a) => {
            for x in a {
                plan_value(b, x)
            }
            le_word(b, if matches!(v, V::List(_)) { 6 } else { 7 });
            le_word(b, a.len())
        }
        _ => {
            le_word(b, 3);
            blob(b, v.text())
        }
    }
}

/// Loan an already parsed value in js/value preorder, preserving node identity.
pub fn tree<'a>(v: &'a Json, refs: &mut Vec<&'a Json>) -> Vec<u8> {
    let mut b=Vec::new();
    let mut todo=vec![("",v)];
    while let Some((key,v))=todo.pop() {
        refs.push(v);
        blob(&mut b,key);
        match v {
            Json::Null=>{b.push(0); b.extend(0u64.to_le_bytes())}
            Json::Bool(x)=>{b.push(1); b.extend((*x as u64).to_le_bytes())}
            Json::Number(n)=>{
                if let Some(x)=n.as_u64(){b.push(6); b.extend(x.to_le_bytes())}
                else if let Some(x)=n.as_i64(){b.push(7); b.extend(x.to_le_bytes())}
                else {b.push(2); b.extend(n.as_f64().unwrap().to_le_bytes())}
            }
            Json::String(s)=>{b.push(3); blob(&mut b,s)}
            Json::Array(a)=>{
                b.push(4); le_word(&mut b,a.len());
                todo.extend(a.iter().rev().map(|x|("",x)));
            }
            Json::Object(a)=>{
                b.push(5); le_word(&mut b,a.len());
                todo.extend(a.iter().rev().map(|(k,x)|(k.as_str(),x)));
            }
        }
    }
    b
}
