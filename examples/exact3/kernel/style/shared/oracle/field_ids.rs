use exact_kernel_style::{StyleId, StyleMask};
fn bytes(v: impl IntoIterator<Item = u8>) {
    for b in v {
        print!("{b:02x}")
    }
}
fn main() {
    for batch in 0..16 {
        bytes([batch]);
        for bit in 0..16 {
            let pos = 16 * u32::from(batch) + bit;
            let id = StyleId::from_bit(pos).unwrap();
            let bits = (id.codec() as u32)
                | (u32::from(id.admits_auto()) << 8)
                | (u32::from(id.refuses_percent()) << 9)
                | (u32::from(id.affects_layout()) << 10)
                | (u32::from(id.affects_text()) << 11)
                | (u32::from(id.inherited()) << 12);
            bytes(bits.to_le_bytes());
            bytes(id.bit().to_le_bytes());
        }
        println!();
    }
    assert!(StyleId::from_bit(256).is_none());
    let masks = [
        StyleMask::EMPTY,
        StyleMask::ALL,
        StyleMask::LAYOUT,
        StyleMask::TEXT,
        StyleMask::INHERITED,
        StyleMask::RESERVED,
        StyleMask::rare(),
        StyleMask::cold(),
        StyleMask::ordinary(),
        StyleMask::of(StyleId::from_bit(255).unwrap()),
    ];
    for (i, m) in masks.into_iter().enumerate() {
        bytes([16 + i as u8]);
        for w in m.words {
            bytes(w.to_le_bytes())
        }
        bytes(m.count().to_le_bytes());
        for id in m.iter() {
            bytes([id.bit() as u8])
        }
        for group in [
            StyleMask::ordinary()
                .minus(StyleMask::cold())
                .minus(StyleMask::rare()),
            StyleMask::cold(),
            StyleMask::rare(),
            StyleMask::ALL.minus(StyleMask::ordinary()),
        ] {
            let sub = m.intersect(group);
            for w in sub.words {
                bytes(w.to_le_bytes())
            }
            bytes(sub.count().to_le_bytes());
        }
        println!();
    }
}
