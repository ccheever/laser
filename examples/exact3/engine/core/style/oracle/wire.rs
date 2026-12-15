use super::*;
fn append(data: &mut Vec<u8>, raw: &[u8], max_bytes: usize, max_rules: usize) {
    let result = StyleIr::decode_bounded(raw, max_bytes, max_rules);
    if let Ok(ir) = &result {
        assert_eq!(ir.encode().unwrap(), raw);
    }
    for n in [
        raw.len() as u32,
        max_bytes as u32,
        max_rules as u32,
        code(result),
    ] {
        data.extend(n.to_le_bytes());
    }
    data.extend(raw);
}
fn encoded(rules: &[StyleRule]) -> Vec<u8> {
    let ir = StyleIr::compile(rules).unwrap();
    let bytes = ir.encode().unwrap();
    assert_eq!(StyleIr::decode(&bytes).unwrap(), ir);
    bytes
}
fn checked(raw: &[u8], data: &mut Vec<u8>) {
    append(data, raw, u32::MAX as usize, u32::MAX as usize);
}
pub fn collect() {
    let mut pairs = vec![];
    let mut rows = vec![];
    for (i, v) in candidates().into_iter().enumerate() {
        let Some(p) = (1..=87)
            .chain([0x8000, 0xffff])
            .find(|p| StyleIr::compile(&[rule(*p, v)]).is_ok())
        else {
            continue;
        };
        let mut r = rule(p, v);
        let flags = i % 16;
        r.selector = Selector {
            hover: flags & 1 != 0,
            focus: flags & 2 != 0,
            last_child: flags & 4 != 0,
            attribute: (flags & 8 != 0).then_some((0xffff - i as u16, i as u16 * 23)),
        };
        r.specificity = (i % 3) as u16;
        r.order = (i % 7) as u32 * 0x12345678;
        r.operand = match i % 3 {
            0 => StyleOperand::Value(v),
            1 => StyleOperand::Implied(v),
            _ => StyleOperand::Var {
                token: 32767,
                fallback: Some(v),
            },
        };
        rows.push(r);
        let raw = encoded(&[r]);
        for n in words(v) {
            pairs.extend(n.to_le_bytes())
        }
        pairs.extend((raw.len() as u32).to_le_bytes());
        pairs.extend(raw);
    }
    std::fs::write("rules.bin", pairs).unwrap();
    let mut whole = vec![];
    rows.reverse();
    let mut null = rule(1, V::Auto);
    null.operand = StyleOperand::Var {
        token: 7,
        fallback: None,
    };
    rows.push(null);
    ordered(&rows);
    for slice in [&rows[0..0], &rows[..1], &rows[..64], &rows[..65], &rows[..]] {
        let raw = encoded(slice);
        for n in [slice.len(), 64] {
            append(&mut whole, &raw, 16384, n);
        }
    }
    std::fs::write("programs.bin", whole).unwrap();
    let calc = rule(
        1,
        V::Calc(CalcExpr {
            length: 64,
            basis_points: 2500,
        }),
    );
    let bytes = encoded(&[calc]);
    let mut bad = vec![];
    for n in 0..=bytes.len() {
        checked(&bytes[..n], &mut bad);
    }
    for (i, v) in [
        (3, 0),
        (4, 2),
        (8, 255),
        (12, 3),
        (20, 99),
        (22, 16),
        (23, 4),
        (24, 3),
        (23, 1),
    ] {
        let mut copy = bytes.clone();
        copy[i] = v;
        checked(&copy, &mut bad);
    }
    let mut hover = rule(1, V::Auto);
    hover.selector.hover = true;
    let mut focus = hover;
    focus.selector.hover = false;
    focus.selector.focus = true;
    focus.order = 1;
    let mut attr = hover;
    attr.selector.attribute = Some((0xffff, 0x33));
    attr.selector.last_child = true;
    let pair = encoded(&[hover, focus]);
    let mut wrong = pair.clone();
    let tail = wrong.len() - 16;
    wrong[tail + 4] = 1;
    wrong[tail + 12] = 0;
    checked(&wrong, &mut bad);
    let mut reversed = pair.clone();
    reversed[16..20].copy_from_slice(&2u32.to_le_bytes());
    checked(&reversed, &mut bad);
    for raw in [
        bytes,
        pair,
        encoded(&[attr]),
        encoded(&[null]),
        encoded(&[rule(1, V::MathPx(7, (-17.375f64).to_le_bytes()))]),
        encoded(&[rule(0xffff, V::Align(Align::Baseline))]),
    ] {
        for n in 12..raw.len() {
            let mut short = raw[..n].to_vec();
            short[8..12].copy_from_slice(&((n - 12) as u32).to_le_bytes());
            checked(&short, &mut bad);
        }
        let mut seed = 0xcebaba12u32;
        for i in 0..raw.len() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut changed = raw.clone();
            changed[i] ^= 1 + ((seed >> 25) as u8);
            checked(&changed, &mut bad);
        }
        append(&mut bad, &raw, raw.len() - 1, 0);
        append(&mut bad, &raw, raw.len(), 0);
    }
    append(&mut bad, b"fake", 0, 1);
    std::fs::write("malformed.bin", bad).unwrap();
}

fn ordered(rows: &[StyleRule]) {
    let raw = encoded(rows);
    let mut data = vec![];
    data.extend((rows.len() as u32).to_le_bytes());
    for r in rows {
        let rec = encoded(&[*r]);
        let n = 2 + u16::from_le_bytes(rec[12..14].try_into().unwrap()) as usize;
        data.extend(&rec[12..12 + n]);
    }
    data.extend(raw);
    std::fs::write("ordered.bin", data).unwrap();
}
