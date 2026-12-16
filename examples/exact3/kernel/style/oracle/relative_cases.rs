// Preserve public iterator order, including the source of every retained unit.
use exact_kernel_style::{
    style::relative::{Relative, Unit},
    StyleId, StyleMask, StyleProps, StyleValue,
};

fn emit(data: Vec<u8>) {
    print!("relative ");
    for x in data {
        print!("{x:02x}");
    }
    println!();
}
fn copy(a: &[u8], b: &[u8], mask: StyleMask) {
    let mut left = Relative::default();
    let mut right = Relative::default();
    for (ids, dst, unit) in [(a, &mut left, Unit::Em), (b, &mut right, Unit::Rem)] {
        for (i, &id) in ids.iter().enumerate().rev() {
            dst.put(
                StyleId::from_bit(id.into()).unwrap(),
                Some((unit.clone(), i as f32)),
            );
        }
    }
    let before = right.clone();
    left.copy(&right, mask);
    assert_eq!(right, before);
    let rows: Vec<_> = left.iter().collect();
    let mut data = vec![0];
    for n in [a.len(), b.len(), rows.len()] {
        data.extend((n as u16).to_le_bytes());
    }
    for w in mask.words {
        data.extend(w.to_le_bytes());
    }
    data.extend(a);
    data.extend(b);
    for (id, unit, index) in rows {
        let i = index as usize;
        let handle = match unit {
            Unit::Em => {
                assert_eq!(id.bit(), a[i] as u32);
                i
            }
            Unit::Rem => {
                assert_eq!(id.bit(), b[i] as u32);
                i + 256
            }
            _ => unreachable!(),
        };
        data.extend((handle as u16).to_le_bytes());
    }
    emit(data);
}
fn equality() {
    let values = [
        (8u8, 0u8, 0., None),
        (0, 0, 0., Some(Unit::Rem)),
        (0, 0, -0., Some(Unit::Rem)),
        (0, 0, f32::NAN, Some(Unit::Rem)),
        (2, 0, 1., Some(Unit::Em)),
        (3, 1, 1., Some(Unit::TextStyle(1))),
        (3, 2, 1., Some(Unit::TextStyle(2))),
        (5, 2, 1., Some(Unit::Ramp(2))),
        (5, 2, 2., Some(Unit::Ramp(2))),
        (6, 2, 2., Some(Unit::TextStyleAtMost(2))),
    ];
    for a in &values {
        for b in &values {
            let mut data = vec![1];
            for &(tag, arg, x, _) in [a, b] {
                data.extend([tag, arg]);
                data.extend(x.to_bits().to_le_bytes());
            }
            data.push((a.3.clone().map(|u| (u, a.2)) == b.3.clone().map(|u| (u, b.2))) as u8);
            emit(data);
        }
    }
}
fn resolved(id: StyleId, initial: Option<f32>, px: f32) {
    let mut live = StyleProps::default();
    if let Some(n) = initial {
        assert!(live.set_resolved(id, n));
    }
    live.relative.put(id, Some((Unit::Em, 2.)));
    let mut candidate = StyleProps::default();
    let text = if id == StyleId::LineHeight {
        format!("{}px", exact_num::Shortest(f64::from(px)))
    } else {
        String::new()
    };
    let value = if text.is_empty() {
        StyleValue::Number(px as f64)
    } else {
        StyleValue::Text(text.as_str().into())
    };
    let accepted = candidate.set_dynamic(id, &value).is_ok();
    let present = live.mask.has(id);
    let same = accepted && present && live.get(id) == candidate.get(id);
    let before = live.clone();
    let changed = live.set_resolved(id, px);
    assert_eq!(live.relative, before.relative);
    assert_eq!(live.written, before.written);
    assert_eq!(live.mask.has(id), present || changed);
    let expected = if changed { &candidate } else { &before };
    assert_eq!(live.get(id), expected.get(id));
    let mut data = vec![
        2,
        id.bit() as u8,
        present as u8,
        accepted as u8,
        same as u8,
        changed as u8,
    ];
    data.extend(px.to_bits().to_le_bytes());
    data.push(text.len() as u8);
    data.extend(text.as_bytes());
    emit(data);
}

fn main() {
    let all: Vec<_> = (0..=255).collect();
    let edges = [0, 1, 63, 64, 65, 127, 128, 191, 192, 254, 255];
    for a in [&[][..], &[63, 128, 255], &edges, &all] {
        for b in [&[][..], &[0, 1, 64, 191, 254], &edges, &all] {
            for mask in [
                StyleMask::EMPTY,
                StyleMask::ALL,
                StyleMask::INHERITED,
                StyleMask::TEXT,
            ] {
                copy(a, b, mask);
            }
        }
    }
    equality();
    for id in [
        StyleId::FontSize,
        StyleId::LineHeight,
        StyleId::PaddingLeft,
        StyleId::LetterSpacing,
    ] {
        for initial in [None, Some(16.)] {
            for px in [
                -1.,
                -0.,
                0.,
                0.1,
                16.,
                23.,
                f32::MAX,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NAN,
            ] {
                resolved(id, initial, px);
            }
        }
    }
}
