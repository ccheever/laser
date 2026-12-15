include!(env!("BUILDER_BINDINGS"));
use exact_plan::{asm::Asm, builder::PlanBuilder, Value};

fn inputs(seed: u64, n: u32) -> Vec<u8> {
    let mut state = seed;
    let mut b = PlanBuilder::new(1, 2);
    let mut data = n.to_le_bytes().to_vec();
    for i in 0..n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key = ((state >> 32) as u32) % (1 + n / 2);
        let s = match key % 6 {
            0 => String::new(),
            1 => format!("🎲{key}"),
            2 => format!("abcdefgh{key:08}"),
            3 => format!("\0{}", "a".repeat(key as usize % 37)),
            4 => format!("因{key}"),
            _ => format!("{key:X}"),
        };
        data.extend((s.len() as u32).to_le_bytes());
        data.extend(s.as_bytes());
        let id = b.str(&s);
        data.extend(id.0.to_le_bytes());
        let yes = (state >> 31) & 1 == 1;
        data.push(yes.into());
        let mut a = Asm::new();
        a.str(id).bool(yes);
        let body = b.code(a);
        data.extend(body.offset.to_le_bytes());
        data.extend(body.len.to_le_bytes());
        let base = b.no_data();
        let value = b.data(&Value::Bool(yes));
        assert_eq!((base.offset, base.len), (value.offset, 0));
        assert_eq!(base.offset, 2 * i);
        data.extend(value.offset.to_le_bytes());
        data.extend(value.len.to_le_bytes());
    }
    let p = b.plan();
    data.extend((p.strings.len() as u32).to_le_bytes());
    for s in p.strings.iter() {
        data.extend(s.as_bytes());
    }
    data.extend_from_slice(&p.code);
    data.extend_from_slice(&p.data);
    data
}

fn main() {
    // Capture a compact case for all three runners, including sanitizer.
    std::fs::write("intern.bin", inputs(0x1fa8, 41)).unwrap();
    let mut calls = 0;
    for seed in 0..4096 {
        let n = 1 + seed % 512;
        let mut batch = inputs(seed.into(), n);
        assert_eq!(ffi::plan_builder_observe(&batch).unwrap(), 0, "seed {seed}");
        calls += n;
        batch.pop();
        assert_ne!(ffi::plan_builder_observe(&batch).unwrap(), 0, "seed {seed}");
    }
    println!("{calls}");
}
