use exact_core_plan::paint::{
    AnimEasing as E, AnimEntry, AnimList, AnimStop, ShadowColour as C, ShadowLayer, ShadowList,
};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn word(bytes: &mut Vec<u8>, n: u32) {
    bytes.extend(n.to_le_bytes());
}

pub(super) fn shadows(s: &ShadowList) -> Vec<u8> {
    let mut bytes = Vec::new();
    word(&mut bytes, s.layers().len() as u32);
    for layer in s.layers() {
        for n in layer.geometry {
            word(&mut bytes, n);
        }
        match layer.colour {
            C::Fixed(n) => {
                bytes.push(0);
                word(&mut bytes, n);
            }
            C::Pair(pair) => {
                bytes.push(1);
                for n in pair {
                    word(&mut bytes, n);
                }
            }
        }
        bytes.push(layer.inset as u8);
    }
    bytes
}
fn easing(bytes: &mut Vec<u8>, e: E) {
    match e {
        E::Linear => bytes.push(0),
        E::Ease => bytes.push(1),
        E::EaseIn => bytes.push(2),
        E::EaseOut => bytes.push(3),
        E::EaseInOut => bytes.push(4),
        E::CubicBezier(points) => {
            bytes.push(5);
            for n in points {
                word(bytes, n);
            }
        }
    }
}
pub(super) fn anims(a: &AnimList) -> Vec<u8> {
    let mut bytes = vec![a.is_exit() as u8];
    word(&mut bytes, a.entries().len() as u32);
    for e in a.entries() {
        word(&mut bytes, e.name.len() as u32);
        bytes.extend(e.name.as_bytes());
        for v in [e.duration_ms, e.delay_ms, e.iterations] {
            word(&mut bytes, v);
        }
        bytes.extend([e.infinite as u8, e.paused as u8, e.direction, e.fill_mode]);
        easing(&mut bytes, e.easing);
        word(&mut bytes, e.stops.len() as u32);
        for stop in &e.stops {
            word(&mut bytes, stop.offset);
            let fields = [
                stop.easing.is_some(),
                stop.opacity.is_some(),
                stop.translate.is_some(),
                stop.scale.is_some(),
                stop.rotate.is_some(),
                stop.background.is_some(),
            ];
            bytes.push(
                fields
                    .iter()
                    .enumerate()
                    .fold(0, |mask, (i, &b)| mask | ((b as u8) << i)),
            );
            if let Some(value) = stop.easing {
                easing(&mut bytes, value);
            }
            if let Some(value) = stop.opacity {
                word(&mut bytes, value);
            }
            if let Some(pair) = stop.translate {
                for n in pair {
                    word(&mut bytes, n);
                }
            }
            if let Some(value) = stop.scale {
                word(&mut bytes, value);
            }
            if let Some(value) = stop.rotate {
                word(&mut bytes, value);
            }
            if let Some(pair) = stop.background {
                for n in pair {
                    word(&mut bytes, n);
                }
            }
        }
    }
    bytes
}

pub fn emit() {
    let mut bits = vec![
        0, 1, 0x80000000, 0x80000001, 0x7f7fffff, 0x7f800000, 0xff800000, 0x7fc01234, 0xff811111,
        0xbf800000,
    ];
    bits.extend(0x3f7fffea..=0x3f80000c);
    let mut seed = 0x3eedu32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        bits.push(seed);
    }
    for n in bits {
        println!(
            "press\t{n}\t{}\t{}",
            exact_core_plan::paint::press_opacity_active(f32::from_bits(n)),
            exact_core_plan::paint::press_scale_active(f32::from_bits(n))
        );
    }
    let layers = [
        ShadowLayer {
            geometry: [0, 1, 2, 3],
            colour: C::Fixed(0xff001122),
            inset: false,
        },
        ShadowLayer {
            geometry: [4, 0x80000000, 0x7fc01234, 7],
            colour: C::Pair([1, 2]),
            inset: true,
        },
    ];
    for count in 0..=2 {
        let list = ShadowList::new(layers[..count].into());
        let mut other = list.layers().to_vec();
        if let Some(layer) = other.last_mut() {
            layer.inset = !layer.inset;
        }
        let other = ShadowList::new(other.into());
        println!(
            "shadow\t{}\t{}\t{}\t{}\tfalse",
            hex(&shadows(&list)),
            hex(&shadows(&other)),
            list == other,
            list.layers().len()
        );
    }
    for (i, e) in [
        E::Linear,
        E::Ease,
        E::EaseIn,
        E::EaseOut,
        E::EaseInOut,
        E::CubicBezier([0, 2, 3, 4]),
    ]
    .into_iter()
    .enumerate()
    {
        let empty = AnimStop {
            offset: 0,
            easing: None,
            opacity: None,
            translate: None,
            scale: None,
            rotate: None,
            background: None,
        };
        let entry = AnimEntry {
            name: "move-🌿".into(),
            duration_ms: 120f32.to_bits(),
            delay_ms: 0,
            iterations: 0,
            infinite: true,
            paused: i % 2 == 0,
            direction: [0, 1, 2, 3, 4, 255][i],
            fill_mode: [0, 1, 2, 3, 255, 4][i],
            easing: e,
            stops: Box::new([
                empty,
                AnimStop {
                    offset: 1f32.to_bits(),
                    easing: Some(e),
                    opacity: Some(0),
                    translate: Some([10, 20, 30, 40]),
                    scale: Some(1234),
                    rotate: Some(0),
                    background: Some([12, 23]),
                },
            ]),
        };
        let list = AnimList::new(vec![entry; i % 3 + 1].into(), i % 2 == 1);
        let mut other = list.entries().to_vec();
        if i % 3 == 1 {
            other[0].stops[1].scale = Some(0);
        }
        let other = AnimList::new(
            other.into(),
            if i % 3 == 2 {
                !list.is_exit()
            } else {
                list.is_exit()
            },
        );
        println!(
            "anim\t{}\t{}\t{}\t{}\t{}",
            hex(&anims(&list)),
            hex(&anims(&other)),
            list == other,
            list.entries().len(),
            list.is_exit()
        );
    }
}
