// Compare the slot list and decision protocol to public, unmodified methods.
use exact_kernel_style::{
    style::relative::{Relative, Unit},
    StyleId, StyleMask, StyleProps, StyleValue,
};
use laser_style as k;

fn sample(state: &mut u64) -> u32 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*state >> 32) as u32
}

fn copies(state: &mut u64) -> bool {
    let mut old = Relative::default();
    let mut src = Relative::default();
    let mut mask = StyleMask::EMPTY;
    let mut a = [0; 8];
    let mut b = [0; 8];
    let (mut na, mut nb) = (0, 0);
    for i in 0..(sample(state) % 9) {
        let v = sample(state);
        let key = i * 32 + (v & 31);
        let id = StyleId::from_bit(key).unwrap();
        if v & 32 != 0 {
            a[na] = key;
            old.put(id, Some((Unit::Em, na as f32)));
            na += 1;
        }
        if v & 64 != 0 {
            b[nb] = key;
            src.put(id, Some((Unit::Rem, nb as f32)));
            nb += 1;
        }
        if v & 128 != 0 {
            mask.set(id);
        }
    }
    let mut plan = [u32::MAX; 256];
    let n = k::ks_relative_copy(&a[..na], &b[..nb], &mask.words, &mut plan).unwrap();
    old.copy(&src, mask);
    let mut count = 0;
    for (id, unit, pos) in old.iter() {
        let slot = pos as usize;
        let (index, key) = match unit {
            Unit::Em => (slot, a[slot]),
            Unit::Rem => (slot + 256, b[slot]),
            _ => unreachable!(),
        };
        assert_eq!((plan[count], id.bit()), (index as u32, key));
        count += 1;
    }
    assert_eq!(count, n as usize);
    assert_eq!(plan[count], u32::MAX);
    count != 0
}

fn expression(text: &str) -> Unit {
    let mut style = StyleProps::default();
    style
        .set_dynamic(StyleId::FontSize, &StyleValue::Text(text.into()))
        .unwrap();
    let unit = style.relative.get(StyleId::FontSize).unwrap().0;
    assert!(matches!(&unit, Unit::FontMath(_)));
    unit
}

fn equal(state: &mut u64, units: &[Unit; 2]) -> bool {
    let pair = |v: u32, bits: u32| {
        let i = (v >> 8) & 1;
        let tag = v % 5;
        let (unit, kind, arg) = match tag {
            0 => (None, 8, 0),
            1 => (Some(Unit::Em), 2, 0),
            2 => (Some(Unit::TextStyle(i as u8)), 3, i),
            _ => (Some(units[i as usize].clone()), 7, i),
        };
        let row = k::KsRelativeEntry {
            row: 64,
            unit: kind,
            argument: arg,
            valueBits: bits,
        };
        (unit.map(|u| (u, f32::from_bits(bits))), row)
    };
    let x = sample(state);
    let y = sample(state);
    let p = sample(state);
    let q = match sample(state) & 3 {
        0 => sample(state),
        1 => 0x7fc00000,
        _ => p,
    };
    let (a, left) = pair(x, p);
    let (b, right) = pair(y, q);
    let expr = match (&a, &b) {
        (Some((Unit::FontMath(a), _)), Some((Unit::FontMath(b), _))) => a == b,
        _ => false,
    };
    let same = k::ks_relative_equal(left, right, expr).unwrap();
    assert_eq!(same, a == b);
    same
}

fn resolve(state: &mut u64) -> (bool, bool) {
    let x = sample(state);
    let id = [
        StyleId::FontSize,
        StyleId::LineHeight,
        StyleId::PaddingLeft,
        StyleId::LetterSpacing,
    ][(x & 3) as usize];
    let px = match x >> 29 {
        0 => 0.,
        1 => 16.,
        2 => -0.,
        _ => f32::from_bits(sample(state)),
    };
    let mut bytes = [0; 96];
    let n = k::ks_style_props_pixels(id.bit(), px.to_bits(), &mut bytes).unwrap() as usize;
    let value = if id == StyleId::LineHeight {
        let expected = format!("{}px", exact_num::Shortest(f64::from(px)));
        assert_eq!(&bytes[..n], expected.as_bytes());
        StyleValue::Text(expected.into())
    } else {
        assert_eq!(n, 0);
        StyleValue::Number(f64::from(px))
    };
    let mut live = StyleProps::default();
    if x & 4 != 0 {
        live.set_resolved(id, 16.);
    }
    live.relative.put(id, Some((Unit::Em, 2.)));
    let mut patch = StyleProps::default();
    let admitted = patch.set_dynamic(id, &value).is_ok();
    let mut mask = StyleMask::EMPTY;
    let mut action = k::ks_style_props_set_resolved(
        id.bit(),
        &live.mask.words,
        u32::from(admitted),
        &mut mask.words,
    )
    .unwrap();
    if action == 1 {
        let answer = if live.get(id) == patch.get(id) { 2 } else { 3 };
        action =
            k::ks_style_props_set_resolved(id.bit(), &live.mask.words, answer, &mut mask.words)
                .unwrap();
    }
    let changed = live.set_resolved(id, px);
    assert_eq!(action, if changed { 2 } else { 0 });
    assert_eq!(
        mask,
        if changed {
            StyleMask::of(id)
        } else {
            StyleMask::EMPTY
        }
    );
    assert_eq!(live.relative.get(id), Some((Unit::Em, 2.)));
    (changed, n != 0)
}

fn main() {
    let mut seed = 0x5e1ec7ed;
    let n = 1_000_000;
    for text in ["calc(1em + 2px)", "calc(1em + 3px)"] {
        let mut invalid = StyleProps::default();
        assert!(invalid
            .set_dynamic(StyleId::FontSize, &StyleValue::Text(text.into()))
            .is_err());
    }
    let units = [expression("calc(50% - 7px)"), expression("calc(50% - 8px)")];
    let mut counts = [0u32; 4];
    for _ in 0..n {
        counts[0] += u32::from(copies(&mut seed));
        counts[1] += u32::from(equal(&mut seed, &units));
        let (changed, text) = resolve(&mut seed);
        counts[2] += u32::from(changed);
        counts[3] += u32::from(text);
    }
    println!("{n} {counts:?}");
}
