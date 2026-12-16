use crate::bake::BakedSession;
use exact_kernel_style::{Dimension, Display, Overflow, PropId, PropValue};

fn put(s: &mut Vec<u8>, v: u32) {
    s.extend(v.to_le_bytes());
}
fn text(strings: &mut Vec<u8>, name: Option<&str>) -> u32 {
    let Some(name) = name else { return u32::MAX };
    let i = strings.len().try_into().unwrap();
    put(strings, name.len().try_into().unwrap());
    strings.extend(name.as_bytes());
    i
}

pub fn pack(runner: &BakedSession, vp: (f32, f32), answered: bool) -> Vec<u8> {
    pack_ids(runner, vp, answered, runner.preorder_ids())
}

pub fn pack_ids(runner: &BakedSession, vp: (f32, f32), answered: bool, ids: impl IntoIterator<Item=u32>) -> Vec<u8> {
    let mut count = 0u32;
    let mut b = Vec::new();
    let mut strings = Vec::new();
    for x in [
        vp.0.to_bits(),
        vp.1.to_bits(),
        u32::from(answered),
        count,
    ] {
        put(&mut b, x);
    }
    for id in ids {
        let Some(n) = runner.tree().node(id) else { continue };
        count += 1;
        let f = runner.frame(id);
        let s = n.style;
        for x in [
            id,
            n.parent.unwrap_or(!0),
            runner.site_of(id).map_or(!0, |x| x.0),
            n.node_type as u32,
            f.y.to_bits(),
            f.width.to_bits(),
            f.height.to_bits(),
            u32::from(s.display == Display::None),
            u32::from(s.overflow_y == Overflow::Hidden),
            s.flex_grow.to_bits(),
        ] {
            put(&mut b, x);
        }
        for dim in [&s.width, &s.height, &s.max_height, &s.padding_bottom] {
            let (kind, bits) = match dim {
                Dimension::Auto => (0, 0),
                Dimension::Points(v) => (1, v.to_bits()),
                _ => (2, 0),
            };
            put(&mut b, kind);
            put(&mut b, bits);
        }
        put(&mut b, text(&mut strings, Some(n.node_type.name())));
        put(&mut b, text(&mut strings, n.props.str(PropId::Type)));
        put(
            &mut b,
            text(&mut strings, n.props.str(PropId::NavigationSplit)),
        );
        let props: Vec<_> = n.props.iter().collect();
        put(&mut b, strings.len().try_into().unwrap());
        put(&mut strings, props.len().try_into().unwrap());
        let first = strings.len();
        strings.resize(first + 12 * props.len(), 0);
        for (i, (key, v)) in props.into_iter().enumerate() {
            let key = text(&mut strings, Some(key.name()));
            let (kind, value) = match v {
                PropValue::Str(s) => (1, text(&mut strings, Some(s))),
                PropValue::Bool(b) => (2, u32::from(*b)),
                _ => (0, 0),
            };
            for (j, word) in [key, kind, value].into_iter().enumerate() {
                let start = first + 12 * i + j * 4;
                strings[start..start + 4].copy_from_slice(&word.to_le_bytes());
            }
        }
    }
    b[12..16].copy_from_slice(&count.to_le_bytes());
    b.extend(strings);
    b
}
