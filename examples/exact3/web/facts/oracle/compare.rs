mod k {
    include!(env!("BINDINGS"));
}
mod reference;
use exact_plan::{asm::Asm, builder::PlanBuilder, RegionKind, TypeKind, Value};

fn main() {
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let skip = std::env::args().nth(2).unwrap_or_default();
    let mut b = PlanBuilder::new(0, 0);
    let flag = b.primitive(TypeKind::Bool);
    let pair = b.record("Reply", &[("ok", flag), ("busy", flag)]);
    let id = b.resource(
        "query",
        "fetch",
        &[],
        pair,
        Some(&Value::record(vec![Value::Bool(false), Value::Bool(true)])),
    );
    let mut asm = Asm::new();
    asm.load_resource(id).field(0);
    let row = b.code(asm);
    let empty = b.code(Asm::new());
    b.region(RegionKind::When, None, None, 0, row, empty, 2);
    let mut state = 0x7acc98b144ca29d1_u64;
    let mut yes = 0;
    let mut no = 0;
    for i in 0..count {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let mut p = b.plan().clone();
        let data = p.resources[0].initial;
        let at = data.offset as usize;
        let field = (state >> 17 & 1) as u16;
        let mut subject = p.code(row).to_vec();
        subject[6..8].copy_from_slice(&field.to_le_bytes());
        let mut value = p.bytes(data).to_vec();
        value[6] = (state >> 32) as u8;
        value[8] = (state >> 40) as u8;
        let selected = i % 17 != 0;
        match i % 13 {
            0 => value[0] = 6,
            1 => value[5 + field as usize * 2] = 3,
            2 => subject[8] = 3,
            3 => subject[6] = 9,
            4 => value[1] = 7,
            5 => subject[5] = 40,
            _ => {}
        }
        let offset = row.offset as usize;
        p.code.to_mut()[offset..offset + subject.len()].copy_from_slice(&subject);
        p.data.to_mut()[at..at + value.len()].copy_from_slice(&value);
        let mut b = PlanBuilder::from_plan(p);
        let marks = reference::mark(&mut b, &[selected]);
        let mut words = [0; 3];
        let split = value.len() as u32;
        value.extend_from_slice(&subject);
        let got = if skip == "mark" {
            0
        } else {
            k::web_baked_mark(
                &value,
                &[],
                &[0, split],
                &[1, split, subject.len() as u32],
                &[selected as u8],
                &mut words,
            )
            .unwrap()
        };
        assert_eq!(
            got,
            marks.len() as i64,
            "mark {i} {value:?}, selected={selected}"
        );
        if let Some(&(region, code)) = marks.first() {
            yes += 1;
            let p = b.plan();
            let d = &p.derives[0];
            let mut payload = p.str(d.name).as_bytes().to_vec();
            let n = payload.len() as u32;
            payload.extend_from_slice(p.code(d.body));
            let expect = reference::branch(p, code).unwrap();
            assert_eq!(words, [region as u32, 1 - expect as u32, 0]);
            let defs = [0, n, n, 3];
            let mut output = [0; 32];
            let size = if skip == "guard" {
                0
            } else {
                k::web_baked_guard(words[1], 0, &mut output).unwrap()
            };
            let mut expected = payload.clone();
            expected.extend_from_slice(p.code(code));
            assert_eq!(&output[..size as usize], expected.as_slice());
            let branch = if skip == "branch" {
                -1
            } else {
                k::web_baked_branch(p.code(code), &payload, &defs).unwrap()
            };
            assert_eq!(branch, expect as i64, "branch {i}: {payload:?}");
            // Compare short and malformed expressions against the same
            // original iterator. Never synthesize an out-of-range derive.
            let mut raw = p.clone();
            let at = d.body.offset as usize;
            let position = (state % 3) as usize;
            raw.code.to_mut()[at + position] = (state >> 23) as u8;
            payload[n as usize + position] = (state >> 23) as u8;
            let mut short = code;
            short.len = ((state >> 9) % 8).min(6) as u32;
            let expected = reference::branch(&raw, short).map_or(-1, |v| v as i64);
            let result = k::web_baked_branch(raw.code(short), &payload, &defs).unwrap();
            assert_eq!(
                result,
                expected,
                "variant {i}: {:?}, {payload:?}",
                raw.code(short)
            );
        } else {
            no += 1;
        }
    }
    println!("{yes} {no}");
}
