use exact_kernel_style::generated::{StyleId, StyleMask, StyleProps};
fn flags(bytes: &mut Vec<u8>, mask: StyleMask) {
    for word in mask.words {
        bytes.extend(word.to_le_bytes());
    }
}
fn cells(style: &StyleProps) -> [u32; 3] {
    [
        style.opacity.to_bits(),
        style.z_index.unwrap_or(i32::MIN) as u32,
        style.rare.safe_area as u32,
    ]
}
fn values(bytes: &mut Vec<u8>, style: &StyleProps) {
    for word in cells(style) {
        bytes.extend(word.to_le_bytes());
    }
}
fn show(base: StyleMask, written: StyleMask, patch: StyleMask, declarations: StyleMask) {
    let mut left = StyleProps::default();
    left.mask = base;
    left.written = written;
    let mut right = StyleProps::default();
    right.mask = patch;
    right.written = declarations;
    left.opacity = 0.75;
    left.z_index = Some(77);
    left.rare.safe_area = 1;
    right.opacity = 0.25;
    right.z_index = Some(-4);
    right.rare.safe_area = 31;
    let mut bytes = Vec::new();
    for mask in [base, written, patch, declarations] {
        flags(&mut bytes, mask);
    }
    for id in [StyleId::Opacity, StyleId::ZIndex, StyleId::SafeArea] {
        bytes.extend(id.bit().to_le_bytes());
    }
    values(&mut bytes, &left);
    values(&mut bytes, &StyleProps::default());
    values(&mut bytes, &right);
    let mut merged = left.clone();
    merged.apply_patch(&right);
    flags(&mut bytes, merged.mask);
    flags(&mut bytes, merged.written);
    values(&mut bytes, &merged);
    for decision in [None, Some(false), Some(true)] {
        let mut result = left.clone();
        if let Some(mark) = decision {
            flags(&mut bytes, left.cleared_mask(patch, mark));
            result.clear_authored(patch, mark);
        } else {
            result.clear(patch);
        }
        flags(&mut bytes, result.mask);
        flags(&mut bytes, result.written);
        values(&mut bytes, &result);
    }
    print!("masks ");
    for b in bytes {
        print!("{b:02x}");
    }
    println!();
}
fn main() {
    for i in 0..16 {
        let bit = |j| {
            if i & (1 << j) != 0 {
                StyleMask::ALL
            } else {
                StyleMask::EMPTY
            }
        };
        show(bit(0), bit(1), bit(2), bit(3));
    }
    show(
        StyleMask::rare(),
        StyleMask::cold(),
        StyleMask::ordinary(),
        StyleMask::INHERITED,
    );
    show(
        StyleMask::LAYOUT,
        StyleMask::TEXT,
        StyleMask::INHERITED,
        StyleMask::ALL,
    );
    for i in [0, 1, 63, 64, 65, 127, 128, 129, 191, 192, 193, 255] {
        let mut mask = StyleMask::EMPTY;
        mask.words[i / 64] = 1u64 << (i % 64);
        show(StyleMask::ALL, mask, mask, StyleMask::EMPTY);
        show(mask, StyleMask::ALL, StyleMask::EMPTY, mask);
    }
    let mut state = 0x34a25b419477efaau64;
    let mut next = || StyleMask {
        words: std::array::from_fn(|_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            state
        }),
    };
    for _ in 0..128 {
        show(next(), next(), next(), next());
    }
}
