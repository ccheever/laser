// Seeded text and retained-list differentials against the production Rust API.
mod pinned {
    include!("main.rs");
    pub fn fields() -> Vec<&'static str> {
        NAMES.split_whitespace().collect()
    }
    pub fn code(s: &str) -> u32 {
        field(s).map_or(u32::MAX, encode)
    }
    pub fn pack(a: &AnimList, s: &ShadowList) -> (Vec<u8>, Vec<u8>) {
        (lists::anims(a), lists::shadows(s))
    }
}
mod k {
    include!(concat!(env!("PAINT_ABI"), "/paint.rs"));
}
use exact_core_plan::paint::*;
use exact_plan::builder::PlanBuilder;
// Raw bit fields use exact equality. Arithmetic uses NaN classification.
fn float(actual: u32, expected: f32, i: u32) {
    if expected.is_nan() {
        assert!(f32::from_bits(actual).is_nan(), "{i} {actual:x}");
    } else {
        assert_eq!(actual, expected.to_bits(), "{i} {expected:?}");
    }
}
fn geometry(i: u32, bits: u32) {
    let v = f32::from_bits(bits);
    let extent = bits.rotate_left(11);
    let size = f32::from_bits(extent);
    let mut op = [0; 6];
    let mut out = [0; 4];
    for code in [12, 13, 17] {
        assert_eq!(k::cp_paint_op(code, bits, bits, 1, &mut op).unwrap(), 0);
        assert_eq!(
            k::cp_paint_apply(&op, extent, extent, extent, &mut out).unwrap(),
            0
        );
        let expected = match code {
            12 => size * v,
            13 => (f64::from(size) * f64::from(v) / 100.).min(f64::from(f32::MAX)) as f32,
            _ => v * 0.01 * size - 0.5 * size,
        };
        float(out[2], expected, i);
        float(
            out[3],
            if code == 17 { v - 0.5 * size } else { expected },
            i,
        );
    }
}
fn main() {
    let names = pinned::fields();
    let clears = ["", "unset", "initial", "inherit", "NONE", "UNSET", "none"];
    let pad = ["", "\r\n", "\t", " ", "\u{2028}", "\u{a0}", "\0", "🌿"];
    let plan = PlanBuilder::new(0, 0);
    let mut random = 0x5eed1234_u32;
    let mut word = Vec::new();
    let mut n = 0;
    let mut invalid = 0;
    let mut scalars = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut bytes = [0; 4];
        let s = ch.encode_utf8(&mut bytes);
        assert_eq!(
            k::cp_baked_scalar_clear(s.as_bytes(), false).unwrap(),
            exact_core_plan::baked::scalar_clear(plan.plan(), Some(s)),
            "{ch:?}"
        );
        scalars += 1;
    }
    for i in 0..1_000_000 {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = random as usize;
        let name = names[(x >> 8) % names.len()].as_bytes();
        word.clear();
        match i % 8 {
            0 => word.extend(name),
            1 => word.extend(&name[..(x >> 4) % name.len()]),
            2 => {
                word.extend(name);
                word[(x >> 6) % name.len()] = (i >> 3) as u8;
            }
            3 => word.extend(random.to_le_bytes()),
            _ => {
                word.extend(pad[(x >> 8) % pad.len()].as_bytes());
                word.extend(clears[(x >> 16) % clears.len()].as_bytes());
                word.extend(pad[(x >> 24) % pad.len()].as_bytes());
            }
        }
        let text = std::str::from_utf8(&word).ok();
        invalid += text.is_none() as usize;
        let mut pool = [0; 64];
        let mut index = [0; 6];
        let field = text.map_or(u32::MAX, pinned::code);
        assert_eq!(k::cp_field(&word).unwrap(), field, "{i} {word:?}");
        let clear = exact_core_plan::baked::scalar_clear(plan.plan(), text);
        assert_eq!(
            k::cp_baked_scalar_clear(&word, false).unwrap(),
            clear,
            "{i} {word:?}"
        );
        assert_eq!(
            k::cp_paint_text(&mut pool, &mut index, &word, true).unwrap(),
            if text.is_some() { 4 } else { u32::MAX },
            "{i} {word:?}"
        );
        assert_eq!(
            k::cp_press_scale_active(random).unwrap(),
            press_scale_active(f32::from_bits(random)),
            "{i} {random}"
        );
        assert_eq!(
            k::cp_press_opacity_active(random).unwrap(),
            press_opacity_active(f32::from_bits(random)),
            "{i} {random}"
        );
        let id = k::cp_paint_text_find(&pool, &index, &word).unwrap();
        assert_eq!(
            id,
            if text.is_some() { 4 } else { u32::MAX },
            "{i} {word:?}"
        );
        let mut changed = word.clone();
        if let Some(first) = changed.first_mut() {
            *first ^= 1;
        } else {
            changed.push(0);
        }
        assert_eq!(
            k::cp_paint_text_find(&pool, &index, &changed).unwrap(),
            u32::MAX,
            "{i} {word:?}"
        );
        let mut write = [0; 6];
        let stage =
            k::cp_paint_publish_inline_translate(60, 2, &word, 0, &[], true, &mut write).unwrap();
        let cleared = text.is_some_and(|s| {
            s.trim_matches(['\t', '\n', '\u{c}', '\r', ' '])
                .eq_ignore_ascii_case("none")
        });
        assert_eq!(
            stage,
            if text.is_none() {
                1
            } else if cleared {
                0
            } else {
                3
            },
            "{i} {word:?}"
        );
        if cleared {
            assert_eq!(write, [60, 2, 1, 0, 0, 0]);
        }
        geometry(i, random);
        let ease = match (x >> 8) % 6 {
            0 => AnimEasing::Linear,
            1 => AnimEasing::Ease,
            2 => AnimEasing::EaseIn,
            3 => AnimEasing::EaseOut,
            4 => AnimEasing::EaseInOut,
            _ => AnimEasing::CubicBezier([random, !random, 0, 1]),
        };
        let stop = AnimStop {
            offset: random,
            easing: (x & 1 != 0).then_some(ease),
            opacity: (x & 2 != 0).then_some(random),
            translate: (x & 4 != 0).then_some([random; 4]),
            scale: (x & 8 != 0).then_some(random),
            rotate: (x & 16 != 0).then_some(random),
            background: (x & 32 != 0).then_some([random; 2]),
        };
        let entry = AnimEntry {
            name: text.unwrap_or("").to_string().into(),
            duration_ms: random,
            delay_ms: !random,
            iterations: 0,
            infinite: true,
            paused: x & 128 != 0,
            direction: i as u8,
            fill_mode: (i >> 8) as u8,
            easing: ease,
            stops: vec![stop; (x >> 20) % 4].into(),
        };
        let a = AnimList::new(vec![entry; (x >> 12) % 3].into(), x & 64 != 0);
        let layer = ShadowLayer {
            geometry: [random; 4],
            colour: if x & 256 == 0 {
                ShadowColour::Pair([random; 2])
            } else {
                ShadowColour::Fixed(random)
            },
            inset: x & 512 != 0,
        };
        let s = ShadowList::new(vec![layer; (x >> 16) % 5].into());
        let (anim, shadow) = pinned::pack(&a, &s);
        let other_a = AnimList::new(a.entries().into(), a.is_exit() ^ (x & 1 == 0));
        let other_s =
            ShadowList::new(s.layers()[..if x & 1 == 0 { 0 } else { s.layers().len() }].into());
        let (anim2, shadow2) = pinned::pack(&other_a, &other_s);
        assert_eq!(
            k::cp_anim_list_equal(&anim, &anim2).unwrap(),
            a == other_a,
            "{i} {anim:?}"
        );
        assert_eq!(
            k::cp_shadow_list_equal(&shadow, &shadow2).unwrap(),
            s == other_s,
            "{i} {shadow:?}"
        );
        let mut dst = [0; 1024];
        assert_eq!(
            k::cp_anim_list_new(&anim, &mut dst, 0).unwrap(),
            0,
            "{i} {anim:?}"
        );
        assert_eq!(&dst[..anim.len()], anim, "{i}");
        assert_eq!(
            k::cp_anim_list_is_exit(&anim).unwrap(),
            a.is_exit(),
            "{i} {anim:?}"
        );
        assert_eq!(
            k::cp_anim_list_entries(&anim).unwrap() as usize,
            a.entries().len(),
            "{i} {anim:?}"
        );
        assert_eq!(
            k::cp_shadow_list_new(&shadow, &mut dst, 0).unwrap(),
            0,
            "{i} {shadow:?}"
        );
        assert_eq!(&dst[..shadow.len()], shadow, "{i}");
        assert_eq!(
            k::cp_shadow_list_layers(&shadow).unwrap() as usize,
            s.layers().len(),
            "{i} {shadow:?}"
        );
        assert_eq!(
            k::cp_anim_list_entries(&anim[..x % anim.len()]).unwrap(),
            u32::MAX,
            "{i} {anim:?}"
        );
        assert_eq!(
            k::cp_shadow_list_layers(&shadow[..x % shadow.len()]).unwrap(),
            u32::MAX,
            "{i} {shadow:?}"
        );
        n += 1;
    }
    println!("{n} {invalid} {scalars}");
}
