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
fn main() {
    let names = pinned::fields();
    let clears = ["", "unset", "initial", "inherit", "NONE", "UNSET", "none"];
    let pad = ["", "\r\n", "\t", " ", "\u{2028}", "\u{a0}", "\0", "🌿"];
    let plan = PlanBuilder::new(0, 0);
    let mut random = 0x5eed1234_u32;
    let mut word = Vec::new();
    let mut n = 0;
    let mut invalid = 0;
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
        let field = text.map_or(u32::MAX, pinned::code);
        assert_eq!(k::cp_field(&word).unwrap(), field, "{i} {word:?}");
        let clear = exact_core_plan::baked::scalar_clear(plan.plan(), text);
        assert_eq!(
            k::cp_baked_scalar_clear(&word, false).unwrap(),
            clear,
            "{i} {word:?}"
        );
        assert_eq!(
            k::cp_paint_text(&mut pool, &word, true).unwrap(),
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
    println!("{n} {invalid}");
}
