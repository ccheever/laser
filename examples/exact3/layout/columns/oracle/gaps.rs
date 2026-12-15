// Appended to a disposable copy so the test can call the private Gap.
// Record whole units supplied by exact-layout and all three Rust answers.
fn main() {
    use std::io::Write;
    let mut out =
        std::io::BufWriter::new(std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap());
    let mut calc = CalcTable::default();
    for text in ["3.5", "9", "0.1", "33.333", "12.5", "99.99", "0.07", "150"] {
        let percent: AuthoredPercentage = text.parse().unwrap();
        let term = |px| CalcExpression {
            px,
            percent,
            ..Default::default()
        };
        let spellings = [
            LengthValue::AuthoredPercent(percent),
            LengthValue::Calc(calc.insert(term(0.))),
            LengthValue::Calc(calc.insert(term(2.))),
        ];
        for raw in (64..=12_800).step_by(37) {
            let width = U::from_raw(raw);
            for count in 0..=40 {
                let (whole, part) = percent.sum_against(width, count);
                out.write_all(&u32::try_from(whole).unwrap().to_le_bytes())
                    .unwrap();
                out.write_all(&part.to_le_bytes()).unwrap();
                for value in spellings {
                    let sum = Gap::new(value, 16., width, &calc).unwrap().sum(count);
                    out.write_all(&u32::try_from(sum).unwrap().to_le_bytes())
                        .unwrap();
                }
            }
        }
    }
}
