// The stock layout builder supplies mixed styles and inline boxes.
include!("properties_text_reference.inc");
use laser_style as k;

fn main() {
    let mut offers = [0; 3];
    let mut baselines = 0;
    let starts = [
        "", "ab", " ", "xy z", "a\r\n", "@", "猫", "✌️", "e\u{301}", "\t",
    ];
    let ends = [
        "", "a", "b c", "@", "𐐀", "\n", "a\tb", "\u{a0}", " |@", "|x", "  ", "🚆",
    ];
    for (i, left) in starts.iter().enumerate() {
        for (j, right) in ends.iter().enumerate() {
            let text = format!("{left}|{right}");
            for variant in 0..8400 {
                let (mut m, p, width, runs) = layout(&text, variant);
                if (i + j) % 3 == 1 {
                    m.advance_em = 0.75;
                    m.line_height_em = 1.375;
                    m.baseline_frac = 0.625;
                }
                let want = floats(m.measure(&runs, &p, width));
                let (bits, s, data) = pack(&m, &runs, &p, width);
                let font = k::KsMonospace {
                    advanceEmBits: bits[0],
                    lineHeightEmBits: bits[1],
                    baselineFracBits: bits[2],
                };
                let paragraph = [
                    bits[3], bits[4], bits[5], bits[6], bits[7], bits[10], bits[11], bits[12],
                ];
                let mut marks = vec![0; s.len()];
                let mut glyphs = vec![0.; s.len()];
                let mut out = [f32::NAN; 3];
                let status = k::ks_monospace_measure(
                    font,
                    &paragraph,
                    &data,
                    s.as_bytes(),
                    bits[8],
                    bits[9],
                    &mut marks,
                    &mut glyphs,
                    &mut out,
                )
                .unwrap();
                let got = [out[0].to_bits(), out[1].to_bits(), out[2].to_bits(), status];
                assert_eq!(got, want, "{text:?} {variant} {bits:?}");
                offers[bits[8] as usize] += 1;
                baselines += status;
            }
        }
    }
    assert_eq!(offers, [604800, 201600, 201600]);
    assert!(baselines > 0 && baselines < 1_008_000);
    println!("{offers:?} {baselines}");
}
