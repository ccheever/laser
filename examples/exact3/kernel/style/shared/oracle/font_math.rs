use exact_kernel_style::{
    style::{
        relative::{Relative, Unit},
        Comparison,
    },
    StyleId, StyleMask, ViewportUnit,
};

fn bytes(data: impl IntoIterator<Item = u8>) {
    for x in data {
        print!("{x:02x}")
    }
}
fn write(rows: &Relative, values: &[Comparison]) {
    for (id, unit, n) in rows.iter() {
        let (kind, arg) = match unit {
            Unit::Rem => (0, 0),
            Unit::Em => (1, 0),
            Unit::TextStyle(i) => (2, i),
            Unit::Hairline => (3, 0),
            Unit::Ramp(i) => (4, i),
            Unit::TextStyleAtMost(i) => (5, i),
            Unit::Viewport(v) => (6, v as u8),
            Unit::FontMath(c) => (7, values.iter().position(|v| v == &c).unwrap() as u8),
        };
        bytes([id.bit() as u8, kind, arg]);
        bytes(n.to_bits().to_le_bytes())
    }
}
fn main() {
    let values = ["min(10px, 20%)", "max(4px, 25%)", "clamp(1px, 50%, 8px)"]
        .map(|s| Comparison::from_css(s).unwrap());
    for seed in 0..40usize {
        let mut old = Relative::default();
        let mut src = Relative::default();
        let mut mask = StyleMask::EMPTY;
        for (j, bit) in [0, 64, 127, 255, 0, 63, 128, 255].into_iter().enumerate() {
            let id = StyleId::from_bit(bit).unwrap();
            let a = (11 * seed + 7 * j) as u8;
            let u = match (seed + j) % 9 {
                0 => Unit::Rem,
                1 => Unit::Em,
                2 => Unit::TextStyle(a),
                3 => Unit::Hairline,
                4 => Unit::Ramp(a),
                5 => Unit::TextStyleAtMost(a),
                6 => Unit::Viewport(ViewportUnit::ALL[(seed + j) % 10]),
                _ => Unit::FontMath(values[(seed + j) % 3].clone()),
            };
            let n = [0., -0., f32::NAN, 1.25, -12.375, f32::INFINITY][(j + seed) % 6];
            if (seed & (1 << (j % 5))) != 0 {
                mask.set(id);
            }
            if j < 4 {
                old.put(id, Some((u, n)))
            } else {
                src.put(id, Some((u, n)))
            }
        }
        print!("{seed:02x}");
        for word in mask.words {
            bytes(word.to_le_bytes())
        }
        write(&old, &values);
        write(&src, &values);
        old.copy(&src, mask);
        bytes([old.iter().count() as u8]);
        write(&old, &values);
        println!();
    }
}
