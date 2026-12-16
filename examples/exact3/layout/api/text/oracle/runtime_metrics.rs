// Feed both executables identical runtime values. Literal floating point
// expressions alone can be folded to a different NaN by LLVM.
use exact_layout::*;
use std::io::{BufWriter, Write};

fn main() {
    let mut args = std::env::args().skip(1);
    let mut state: u64 = args.next().unwrap().parse().unwrap();
    let count: usize = args.next().unwrap().parse().unwrap();
    let traced = args.next().unwrap() == "adapted";
    let mut out = BufWriter::new(std::io::stdout().lock());
    let font = FontId(3);
    for i in 0..=count {
        let bits = if i == 0 {
            0x7fc12345
        } else {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u32
        };
        let mut shaper = DeterministicShaper {
            em: f32::from_bits(std::hint::black_box(bits)),
        };
        text_k::take("call");
        let m = shaper.metrics(font);
        assert_eq!(text_k::take("call") & 8 != 0, traced, "em={bits:x}");
        out.write_all(&bits.to_le_bytes()).unwrap();
        for field in [
            m.ascent,
            m.descent,
            m.line_gap,
            m.x_height,
            m.alphabetic_baseline,
            m.ideographic_baseline,
            m.hanging_baseline,
        ] {
            out.write_all(&field.to_bits().to_le_bytes()).unwrap();
        }
    }
    out.flush().unwrap();
}
