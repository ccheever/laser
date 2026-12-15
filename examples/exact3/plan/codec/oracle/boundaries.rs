use exact_plan::{table_id, Plan, FORMAT_DIGEST, FORMAT_VERSION, MAGIC};
use std::io::Write;

fn wire(mask: u8, after: &[u8]) -> Vec<u8> {
    let mut b = Vec::from(&MAGIC[..]);
    b.extend(FORMAT_VERSION.to_le_bytes());
    b.extend(FORMAT_DIGEST.to_le_bytes());
    b.extend(42u64.to_le_bytes());
    b.extend(0u32.to_le_bytes());
    b.push(mask);
    b.extend(after);
    b
}

fn save(f: &mut impl Write, mode: u8, bytes: &[u8]) {
    let result = match mode {
        0 => Plan::decode(bytes),
        2 => Plan::decode_admitted::<0>(bytes),
        3 => Plan::decode_terminal(bytes),
        11 => Plan::decode_snapshot(bytes, "snapshot"),
        _ => unreachable!(),
    };
    let mask = if mode == 2 { 0 } else { table_id::ALL_MASK };
    let (encoded, error) = match result {
        Ok(p) => (p.encode(), String::new()),
        Err(e) => (vec![], format!("{e:?}")),
    };
    f.write_all(&[mode]).unwrap();
    f.write_all(&mask.to_le_bytes()).unwrap();
    for data in [bytes, encoded.as_slice(), error.as_bytes()] {
        f.write_all(&(data.len() as u32).to_le_bytes()).unwrap();
        f.write_all(data).unwrap();
    }
}

fn main() {
    let mut output = std::fs::File::create("boundaries.bin").unwrap();
    let mut case = |b: &[u8]| save(&mut output, 0, b);
    let valid = wire(0, &[0, 0]);
    case(&valid);
    for i in 0..16 {
        let mut b = valid.clone();
        b[i] ^= 0x80;
        case(&b);
    }
    let mut bad = valid.clone();
    bad[24] = 1;
    bad.insert(28, 255);
    case(&bad);
    for bit in [1, 2, 4, 32] {
        case(&wire(bit, &[255; 4]));
        case(&wire(bit, &[0; 6]));
    }
    for bit in [8, 16] {
        case(&wire(bit, &[0; 4]));
        case(&wire(bit, &[1, 0, 0, 0, 255]));
    }
    // A truncated snapshot_refresh takes priority over a complete,
    // incompatible entry or surface earlier in the same header.
    case(&wire(8 | 32, &[1, 0, 0, 0, b'x', 0, 0]));
    let mut surface = 8u32.to_le_bytes().to_vec();
    surface.extend_from_slice(b"terminal");
    surface.extend([0, 0]);
    case(&wire(16 | 32, &surface));
    case(&wire(128, &[0; 8]));
    case(&wire(128, &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
    for pm in [1, 2, 4, 8, 128, 255] {
        case(&wire(0, &[pm, 0, 0, 0, 0, 0]));
    }
    for count in [1, 128, 129, 255] {
        case(&wire(0, &[0, count]));
    }
    for id in [0u8, 59, 60, 127, 128, 255] {
        for count in [0u32, 1, 0xffffff] {
            let word = (u32::from(id) << 24) | count;
            let mut tail = vec![0, 1];
            tail.extend(word.to_le_bytes());
            case(&wire(0, &tail));
        }
    }
    let id = table_id::LIST_MAXIMA;
    let bit = 1u128 << id;
    let digest = table_id::table_digest(id);
    for mask in [1u128, 1 << 60, 1 << 63, 1 << 64, 1 << 127, (1 << 127) | 2] {
        case(&wire(64, &mask.to_le_bytes()));
    }
    for n in [0, 1, 128, 129, 255] {
        let mut tail = bit.to_le_bytes().to_vec();
        tail.push(n);
        case(&wire(64, &tail));
    }
    for (mask, key) in [
        (0, id),
        (1, 0),
        (bit, id),
        (bit | 1, id),
        (bit, 60),
        (bit, 128),
    ] {
        let mut tail = mask.to_le_bytes().to_vec();
        tail.extend([1, key]);
        tail.extend(digest.to_le_bytes());
        tail.extend([0, 0]);
        case(&wire(64, &tail));
    }
    for second in [id - 1, id] {
        let mut tail = bit.to_le_bytes().to_vec();
        tail.extend([2, id]);
        tail.extend(digest.to_le_bytes());
        tail.push(second);
        tail.extend(digest.to_le_bytes());
        case(&wire(64, &tail));
    }
    // A repeatable set of otherwise valid kernels and identity words.
    let mut seed = 0x435f_3045_f4b7_9c13u64;
    for _ in 0..24 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let p = exact_plan::builder::PlanBuilder::new(seed, seed.rotate_left(15))
            .finish()
            .unwrap();
        case(&p.encode());
    }
    save(&mut output, 2, &wire(0, &[0, 1, 1, 0, 0, 0]));
    save(&mut output, 3, &valid);
    save(&mut output, 11, &valid);
    for s in ["snapshot", "other"] {
        let mut tail = (s.len() as u32).to_le_bytes().to_vec();
        tail.extend(s.as_bytes());
        tail.extend([0, 0]);
        let b = wire(8, &tail);
        save(&mut output, 0, &b);
        save(&mut output, 11, &b);
    }
    let mut both = Vec::new();
    for label in ["snapshot", "terminal"] {
        both.extend((label.len() as u32).to_le_bytes());
        both.extend(label.as_bytes());
    }
    both.extend([0, 0]);
    save(&mut output, 11, &wire(24, &both));
    // A real plan with several invalid header references distinguishes
    // a missing bounds check from the later semantic router check.
    let mut p = exact_plan::builder::PlanBuilder::new(0, 0)
        .finish()
        .unwrap();
    p.snapshot_refresh = Some(exact_plan::SourcesId(0));
    for field in 0..4 {
        if field == 1 {
            p.format = Some(exact_plan::SlotsId(0));
        }
        if field == 2 {
            p.locale = Some(exact_plan::SlotsId(0));
        }
        if field == 3 {
            p.router = Some(exact_plan::SlotsId(0));
        }
        let err = p.validate().unwrap_err();
        output.write_all(&[12]).unwrap();
        output.write_all(&0u128.to_le_bytes()).unwrap();
        for part in [p.encode(), Vec::new(), format!("{err:?}").into_bytes()] {
            output
                .write_all(&(part.len() as u32).to_le_bytes())
                .unwrap();
            output.write_all(&part).unwrap();
        }
    }
    // A settled self-reference does not participate in unsettled order.
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let ty = b.primitive(exact_plan::TypeKind::String);
    let mut asm = exact_plan::asm::Asm::new();
    asm.load_derive(exact_plan::DerivesId(0));
    let body = b.code(asm);
    let id = b.derive("self", ty, body);
    assert_eq!(id.0, 0);
    let mut p = b.finish().unwrap();
    for flag in [false, true] {
        p.derives[0].unsettled = flag;
        let result = p.validate();
        assert_eq!(result.is_err(), flag);
        let err = result.err().map(|e| format!("{e:?}")).unwrap_or_default();
        output.write_all(&[12]).unwrap();
        output.write_all(&0u128.to_le_bytes()).unwrap();
        for part in [p.encode(), Vec::new(), err.into_bytes()] {
            output
                .write_all(&(part.len() as u32).to_le_bytes())
                .unwrap();
            output.write_all(&part).unwrap();
        }
    }
    // A forged typed reference has a presence bit even where the wire
    // uses the same four bytes for None. Keep it through validation.
    let mut p = exact_plan::builder::PlanBuilder::new(1, 2)
        .finish()
        .unwrap();
    p.stack_members.push(exact_plan::StackMembersRow {
        kind: exact_plan::StackMemberKind::Serif,
        family: Some(exact_plan::FamiliesId(u32::MAX)),
    });
    let base = p.encode();
    for i in 0..5 {
        let v = Some(exact_plan::SlotsId(u32::MAX));
        match i {
            1 => p.snapshot_refresh = Some(exact_plan::SourcesId(u32::MAX)),
            2 => p.format = v,
            3 => p.locale = v,
            4 => p.router = v,
            _ => {}
        }
        let mut present = vec![
            p.router.is_some() as u8,
            p.locale.is_some() as u8,
            p.format.is_some() as u8,
            p.snapshot_refresh.is_some() as u8,
        ];
        present.extend(p.types.iter().map(|r| r.elem.is_some() as u8));
        present.extend(p.stack_members.iter().map(|r| r.family.is_some() as u8));
        let mut fields = Vec::new();
        for part in [present, p.encode(), p.structure()] {
            fields.extend((part.len() as u32).to_le_bytes());
            fields.extend(part);
        }
        let error = p.validate().unwrap_err();
        output.write_all(&[14]).unwrap();
        output.write_all(&0u128.to_le_bytes()).unwrap();
        for part in [base.clone(), fields, format!("{error:?}").into_bytes()] {
            output
                .write_all(&(part.len() as u32).to_le_bytes())
                .unwrap();
            output.write_all(&part).unwrap();
        }
    }
}
