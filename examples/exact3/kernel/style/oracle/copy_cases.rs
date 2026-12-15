use exact_kernel_style::generated::{StyleId, StyleMask, StyleProps};

fn mark(style: &mut StyleProps, flags: usize) {
    if flags & 1 != 0 {
        style.rare.safe_area = 31;
    }
    if flags & 2 != 0 {
        style.z_index = Some(-7);
    }
}

fn observations(style: &StyleProps) -> [u8; 5] {
    [
        style.ordinary.rows().is_some() as u8,
        style.rare.rows().is_some() as u8,
        style.cold.rows().is_some() as u8,
        style.rare.safe_area,
        style.z_index.is_some() as u8,
    ]
}

fn copy_case(to: usize, from: usize, selection: StyleMask) {
    let mut target = StyleProps::default();
    let mut source = StyleProps::default();
    mark(&mut target, to);
    mark(&mut source, from);
    target.mask = StyleMask::TEXT;
    target.written = StyleMask::LAYOUT;
    let old = target.clone();
    let mut bytes = vec![];
    bytes.extend(observations(&target));
    bytes.extend(observations(&source));
    target.copy_rows(&source, selection);
    bytes.extend(observations(&target));
    assert_eq!(target.written, old.written);
    assert_eq!(observations(&old)[..], bytes[..5]);
    for id in [StyleId::SafeArea, StyleId::ZIndex, StyleId::Animation] {
        bytes.push(id.bit() as u8);
    }
    for mask in [
        old.mask,
        selection,
        StyleMask::rare(),
        StyleMask::cold(),
        target.mask,
    ] {
        for word in mask.words {
            bytes.extend(word.to_le_bytes());
        }
    }
    print!("transfers ");
    for b in bytes {
        print!("{b:02x}");
    }
    println!();
}
fn main() {
    let set = |id| StyleMask::of(id);
    for to in 0..4 {
        for from in 0..4 {
            for selected in [
                StyleMask::EMPTY,
                StyleMask::ALL,
                StyleMask::INHERITED,
                StyleMask::rare(),
                StyleMask::cold(),
                set(StyleId::SafeArea),
                set(StyleId::ZIndex),
                set(StyleId::Animation),
                set(StyleId::Width),
                set(StyleId::SafeArea).union(set(StyleId::ZIndex)),
            ] {
                copy_case(to, from, selected);
            }
        }
    }
    for id in StyleId::ALL {
        copy_case(0, 0, set(id));
    }
}
