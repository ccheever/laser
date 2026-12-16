#![allow(dead_code)]
use agent_transport::{pack, plan};
use contract::faces as reference;
use exact_plan::*;
use serde_json::{Value, json};
mod agent_transport;
mod inputs;
mod original;

fn hex(data: &[u8]) -> String {
    if data.is_empty() {
        return "-".into();
    }
    data.iter().map(|b| format!("{b:02x}")).collect()
}
fn table((rows, data): (Vec<u32>, Vec<u8>)) -> String {
    let raw: Vec<u8> = rows.iter().flat_map(|x| x.to_le_bytes()).collect();
    format!("{}\t{}", hex(&raw), hex(&data))
}
fn record(p: &Plan, i: usize, face: &Value) {
    let sig = reference::tool_signature(p, i);
    let digest = reference::face_digest(p, i, face);
    println!(
        "face\t{}\t{i}\t{}\t{}\t{digest}",
        table(plan(p)),
        table(pack(face)),
        hex(original::canonical(&sig).as_bytes())
    );
}
fn synthetic() -> Plan {
    let mut p = contract::compile(inputs::APP_SOURCE).unwrap();
    p.types.clear();
    p.fields.clear();
    p.params.clear();
    let mut intern = |name: &str| {
        let i = p.strings.len();
        p.strings.push(name);
        StrId(i as u32)
    };
    let title = intern("Book");
    let id = intern("id");
    let note = intern("会\n\"📖");
    for kind in TypeKind::ALL {
        p.types.push(TypesRow {
            kind,
            name: title,
            elem: None,
            fields: FieldsRange::default(),
        });
    }
    for (name, ty) in [(id, 2), (note, 4), (title, 5)] {
        p.fields.push(FieldsRow {
            name,
            ty: TypesId(ty),
        });
    }
    p.types[6].fields = FieldsRange { start: 0, len: 3 };
    for (kind, elem) in [
        (TypeKind::Option, 6),
        (TypeKind::List, 7),
        (TypeKind::List, 8),
    ] {
        p.types.push(TypesRow {
            kind,
            name: title,
            elem: Some(TypesId(elem)),
            fields: FieldsRange::default(),
        });
    }
    p.params.push(ParamsRow {
        name: note,
        ty: TypesId(9),
    });
    p.params.push(ParamsRow {
        name: id,
        ty: TypesId(0),
    });
    for a in &mut p.actions {
        a.params = ParamsRange { start: 0, len: 2 };
    }
    p.derives[0].ty = TypesId(7);
    p.tools[0].returns = Some(DerivesId(0));
    p
}
#[cfg(not(sweep))]
fn main() {
    inputs::run();
    let p = synthetic();
    for i in 0..p.types.len() {
        let text = reference::type_text(&p, TypesId(i as u32));
        println!("type\t{}\t{i}\t{}", table(plan(&p)), hex(text.as_bytes()));
    }
    for v in [
        Value::Null,
        json!(false),
        json!(""),
        json!(-1),
        json!(i64::MIN),
        json!(u64::MAX),
        json!(-0.0),
        json!(1.25e-15),
        json!(f64::MAX),
        json!(5e-324),
        json!({"title":"\n\t🦀","digest":"drop","x":{"digest":"keep"}}),
        json!({"!":1,"a":[0,1.3,1e15,1e-6],"A":false,"é":"𐐷","\0":"\u{1f}","":{"z":null}}),
        json!([[],{},{"digest":"stay"}]),
        json!({}),
        json!({"digest":null}),
        json!({"digest":{},"meta":{"digest":[]}}),
        json!({"digest":[],"meta":{"digest":{}}}),
    ] {
        let mut removed = v.clone();
        if let Some(map) = removed.as_object_mut() {
            map.remove("digest");
        }
        println!(
            "value\t{}\t{}\t{}",
            table(pack(&v)),
            hex(original::canonical(&v).as_bytes()),
            hex(original::canonical(&removed).as_bytes())
        );
        record(&p, 0, &v);
    }
}
#[cfg(sweep)]
extern crate self as cli_k;
#[cfg(sweep)]
#[path = "abi/faces.rs"]
mod faces;
#[cfg(sweep)]
#[path = "abi/values.rs"]
mod values;
#[cfg(sweep)]
use faces::{cli_face_digest, cli_tool_signature, cli_type_text};
#[cfg(sweep)]
mod adapted;
#[cfg(sweep)]
mod fault;
fn skip(name: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(name)
}
#[cfg(sweep)]
fn main() {
    let mut p = synthetic();
    if let Some(entry) = std::env::args().nth(1) {
        let v = json!({"name":"☑"});
        for (name, ok) in [
            (
                "type_text",
                fault::type_text(&p, TypesId(9)) == reference::type_text(&p, TypesId(9)),
            ),
            (
                "tool_signature",
                fault::tool_signature(&p, 0) == reference::tool_signature(&p, 0),
            ),
            (
                "face_digest",
                fault::face_digest(&p, 0, &v) == reference::face_digest(&p, 0, &v),
            ),
        ] {
            if !ok {
                println!("mismatch {name}");
                std::process::exit(7)
            }
        }
        assert!(entry == "control" || skip(&entry));
        return;
    }
    let mut seed = 0x5ca7a117u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut count = 0;
    for i in 0..1_000_000 {
        let n = next();
        let k = (n % 4) as usize;
        let ty = TypesId((next() % 10) as u32);
        p.params[0].ty = ty;
        p.tools[k].returns = (n & 32 == 0).then_some(DerivesId(0));
        p.tools[k].closed = n & 8 != 0;
        p.tools[k].additive = n & 16 != 0;
        p.tools[k].idempotent = n & 64 != 0;
        let raw = f64::from_bits(next());
        let keys = ["", "digest", "\r\n", "Å", "a", "A", "🦀", "x\0y", "𐐷"];
        let key = keys[next() as usize % keys.len()];
        let mut v = match n % 7 {
            0 => json!(n),
            1 => json!(n as i64),
            2 => json!(raw),
            3 => json!(key),
            4 => json!({"digest":true,"title":key,"x":[null,false,n,raw]}),
            5 => json!([{}, key, [n, raw]]),
            _ => json!({(key):{"digest":n,"items":[raw,n as i64]}}),
        };
        for j in 0..(next() % 4) {
            v = if j % 2 == 0 {
                json!([v])
            } else {
                json!({"b":1,(key):v})
            };
        }
        let (rows, buf) = pack(&v);
        let mut dst = vec![0; buf.len() * 6 + rows.len() * 8 + 32];
        let mut stack = vec![0; rows.len()];
        let mut order = vec![0; rows.len() / 6];
        let mut tmp = order.clone();
        let len = values::cli_canonical(
            false, &rows, &buf, &mut stack, &mut order, &mut tmp, &mut dst,
        )
        .unwrap();
        assert_eq!(
            std::str::from_utf8(&dst[..len as usize]).unwrap(),
            original::canonical(&v),
            "input {i} {v:?}"
        );
        assert_eq!(
            adapted::type_text(&p, ty),
            reference::type_text(&p, ty),
            "input {i} {ty:?}"
        );
        assert_eq!(
            adapted::tool_signature(&p, k),
            reference::tool_signature(&p, k),
            "input {i} {k} {ty:?}"
        );
        assert_eq!(
            adapted::face_digest(&p, k, &v),
            reference::face_digest(&p, k, &v),
            "input {i} {v:?}"
        );
        count += 1;
    }
    println!("seed 5ca7a117 face_entries {count}");
}
