include!(env!("ORDER_BINDINGS"));
fn main() {
    let mut state = 0x1ac7_dabe_21ac_873du64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as u8
    };
    let mut count = 0;
    for n in (0..=512usize).chain([513, 1023, 1024, 4096, 4097, 65536]) {
        for pattern in 0..10 {
            let input: Vec<u8> = (0..n)
                .map(|i| match pattern {
                    0 => 0,
                    1 => i as u8,
                    2 => (n - i) as u8,
                    3 => (i % 3) as u8,
                    4 => (i.min(n - 1 - i) % 250) as u8,
                    5 => next() % 2,
                    6 => next() % 3,
                    7 => next() % 21,
                    8 => next(),
                    _ => ((i * 37 + 3) % 97) as u8,
                })
                .collect();
            let labels: Vec<u8> = input.iter().map(|&b| if b > 127 { 0 } else { b }).collect();
            let mut rows: Vec<_> = labels
                .iter()
                .enumerate()
                .map(|(i, b)| (i, std::str::from_utf8(std::slice::from_ref(b)).unwrap()))
                .collect();
            rows.sort_unstable_by(|(_, a), (_, b)| a.cmp(b));
            let mut actual = vec![u32::MAX; n];
            assert!(ffi::plan_codec_order_probe(&labels, &mut actual).unwrap());
            for (rank, (id, _)) in rows.into_iter().enumerate() {
                assert_eq!(
                    actual[rank] as usize, id,
                    "length {n} pattern {pattern} rank {rank}"
                );
            }
            count += 1;
        }
    }
    images();
    println!("orders matched {count}");
}

fn images() {
    use exact_plan::{asm::Asm, builder::PlanBuilder, StrId};
    use std::io::Write;
    let mut out = std::fs::File::create("extra/format/ranks.bin").unwrap();
    let mut save = |p: &exact_plan::Plan| {
        out.write_all(&[13]).unwrap();
        out.write_all(&0u128.to_le_bytes()).unwrap();
        for v in [p.encode(), p.structure(), Vec::new()] {
            out.write_all(&(v.len() as u32).to_le_bytes()).unwrap();
            out.write_all(&v).unwrap();
        }
    };
    for n in [19, 20, 21, 31, 32, 33, 63, 64, 65, 130] {
        let mut p = PlanBuilder::new(1, 2).finish().unwrap();
        assert!(p.strings.is_empty());
        let mut asm = Asm::new();
        for i in 0..n {
            p.strings.push(["a", "日本語", "é"][(i % 3) as usize]);
            asm.str(StrId(i));
        }
        p.code = asm.finish().into();
        save(&p);
    }
    // A reference to a nonexistent string in the pool and an
    // incomplete operand must fall back to the original ranks.
    let mut p = PlanBuilder::new(1, 2).finish().unwrap();
    p.strings.push("z");
    p.strings.push("a");
    let mut asm = Asm::new();
    asm.str(StrId(2));
    let bytes = asm.finish();
    p.code = bytes.clone().into();
    save(&p);
    p.code = bytes[..3].to_vec().into();
    save(&p);
    p.code = vec![255].into();
    save(&p);

    // Derived from design_edits_cannot_replace_a_string_in_an_overlapping_body.
    // The Rust test checks with_design. Here capture its structure image.
    use exact_plan::{Opcode, TypeKind, Value};
    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::String);
    let code = b.constant(&Value::str("#112233"));
    b.derive("label", ty, code);
    b.theme_entry("ink", "", "#112233");
    let mut p = b.finish().unwrap();
    let mut pool = vec![Opcode::Number as u8];
    pool.extend_from_slice(p.code(code));
    pool.extend([0, 0]);
    p.code = pool.into();
    p.derives[0].body.offset = 1;
    let mut p = exact_plan::Plan::decode(&p.encode()).unwrap();
    save(&p);
    p.code = Vec::new().into();
    save(&p);
}
