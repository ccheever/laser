use exact_kernel_style::style::relative::Unit;
use exact_kernel_style::{StyleId, StyleMask, StyleProps};
fn emit(a: &StyleProps, b: &StyleProps) {
    let mut present = StyleMask::EMPTY;
    let mut relative = StyleMask::EMPTY;
    let mut values = StyleMask::EMPTY;
    for id in StyleMask::ALL.iter() {
        let right = b.relative.get(id);
        if right.is_some() {
            present.set(id);
        }
        if a.relative.get(id) != right {
            relative.set(id);
        }
        if a.get(id) != b.get(id) {
            values.set(id);
        }
    }
    print!("diff ");
    for mask in [
        a.mask,
        a.written,
        b.mask,
        b.written,
        present,
        relative,
        values,
        a.changed_mask(b),
    ] {
        for word in mask.words {
            for x in word.to_le_bytes() {
                print!("{x:02x}");
            }
        }
    }
    println!();
}
fn main() {
    let mut left = StyleProps::default();
    let mut right = StyleProps::default();
    let id = StyleId::FontSize;
    let one = StyleMask::of(id);
    for state in 0..16 {
        let has = |bit| {
            if state & bit != 0 {
                one
            } else {
                StyleMask::EMPTY
            }
        };
        left.mask = has(1);
        left.written = has(2);
        right.mask = has(4);
        right.written = has(8);
        for (a, b) in [
            (None, None),
            (Some((Unit::Em, 1.0)), None),
            (None, Some((Unit::Rem, 1.0))),
            (Some((Unit::Em, 1.0)), Some((Unit::Em, 1.0))),
            (Some((Unit::Em, 1.0)), Some((Unit::Rem, 1.0))),
            (Some((Unit::Rem, 1.0)), Some((Unit::Rem, 2.0))),
        ] {
            left.relative.put(id, a);
            right.relative.put(id, b);
            for px in [16.0, 32.0, f32::NAN] {
                right.font_size = px;
                emit(&left, &right);
            }
        }
    }
    let mut left = StyleProps::default();
    let mut right = StyleProps::default();
    left.mask = StyleMask::ALL;
    left.written = StyleMask::INHERITED;
    left.rare.safe_area = 1;
    left.opacity = 0.5;
    left.z_index = Some(9);
    for id in StyleMask::ALL.iter() {
        right.mask = StyleMask::of(id);
        right.written = StyleMask::TEXT;
        emit(&left, &right);
        emit(&right, &left);
    }
}
