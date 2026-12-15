// Public Rust oracle for the host and its calculation service together.
use exact_layout::*;
use std::io::{BufWriter, Write};
type U = LayoutUnit;
struct Fixed([U; 2]);
impl MeasureLeaf for Fixed {
    fn measure(&self, known: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
        assert_eq!(known, [None; 2]);
        Ok(LeafMetrics::fixed(self.0))
    }
}

fn decimal(p: AuthoredPercentage) -> [u32; 3] {
    if p == AuthoredPercentage::default() {
        return [0; 3];
    }
    for bp in [-1250, 3333] {
        if p == AuthoredPercentage::from_basis_points(bp) {
            return [bp as u32, (bp >> 31) as u32, (-4i32) as u32];
        }
    }
    unreachable!()
}
fn pack(l: LengthValue) -> [u32; 5] {
    use LengthValue::*;
    match l {
        Auto => [0; 5],
        Px(x) => [1, x.to_bits(), 0, 0, 0],
        Percent(x) => [2, x.to_bits(), 0, 0, 0],
        AuthoredPercent(p) => {
            let [a, b, c] = decimal(p);
            [3, 0, a, b, c]
        }
        Calc(id) => [4, id.0, 0, 0, 0],
        Keyword(k) => [5, k as u32, 0, 0, 0],
    }
}

fn main() {
    let mut output =
        BufWriter::new(std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap());
    let mut count = 0;
    for compare in [false, true] {
        let mut calc = CalcTable::default();
        let p = AuthoredPercentage::from_basis_points(3333);
        let q = AuthoredPercentage::from_basis_points(-1250);
        let a = CalcExpression {
            px: -1.25,
            fraction: 0.25,
            percent: p,
        };
        let b = CalcExpression {
            px: 12.5,
            fraction: 0.5,
            percent: q,
        };
        let first = calc.insert(a);
        let second = if compare {
            calc.insert_value(
                CalcValue::compare(CalcFunction::Min, vec![a.into(), b.into()]).unwrap(),
            )
        } else {
            let id = calc.insert(b);
            calc.insert(a);
            calc.insert(b);
            id
        };
        let invalid = calc.insert(CalcExpression {
            px: f64::NAN,
            ..Default::default()
        });
        assert_eq!(invalid.0, 4);
        use LengthValue::*;
        let choices = [
            Auto,
            AuthoredPercent(p),
            AuthoredPercent(q),
            Calc(first),
            Calc(second),
            Keyword(SizeKeyword::MinContent),
            Keyword(SizeKeyword::Stretch),
            Keyword(SizeKeyword::Content),
            Calc(invalid),
            Percent(0.5),
            Px(-1.75),
        ];
        for axes in [
            [HostAxis::Maximum, HostAxis::Definite],
            [HostAxis::Fit, HostAxis::Maximum],
            [HostAxis::Definite, HostAxis::Fit],
        ] {
            for raw in [0, 1, 63, 12345, i32::MAX] {
                let extent = [U::from_raw(raw), U::from_raw(raw / 2)];
                let block = HostBlock::measure(&Fixed(extent), axes).unwrap();
                for length in choices {
                    for slot in 0..4 {
                        let mut style = BoxStyle {
                            position: Position::Relative,
                            ..Default::default()
                        };
                        match slot {
                            0 => style.padding[1] = length,
                            1 => style.inset[2] = length,
                            2 => style.max_size[0] = length,
                            _ => style.max_size[1] = length,
                        }
                        let mut words = vec![
                            compare as u32,
                            axes[0] as u32,
                            axes[1] as u32,
                            raw as u32,
                            (raw / 2) as u32,
                            style.position as u32,
                            style.box_sizing as u32,
                        ];
                        let b = style.border;
                        words.extend([b.top, b.right, b.bottom, b.left].map(|v| v.raw() as u32));
                        for l in style
                            .padding
                            .into_iter()
                            .chain(style.inset)
                            .chain(style.margin)
                            .chain(style.size)
                            .chain(style.max_size)
                        {
                            words.extend(pack(l));
                        }
                        for i in 0..5 {
                            let e = calc.get(CalcId(i));
                            for v in [e.px, e.fraction] {
                                let bits = v.to_bits();
                                words.extend([bits as u32, (bits >> 32) as u32]);
                            }
                            words.extend(decimal(e.percent));
                        }
                        words.push(HostBlock::top_layer_style(&style).position as u32);
                        let result = block.root_style(&style, &calc);
                        let (diag, root) = match &result {
                            Ok(s) => (0, s),
                            Err(UnitDiagnostic::NanInput) => (1, &style),
                            Err(UnitDiagnostic::NeedsIntrinsicSize) => (7, &style),
                            Err(other) => panic!("{other:?}"),
                        };
                        words.extend([diag, root.position as u32]);
                        for l in root
                            .inset
                            .into_iter()
                            .chain(root.margin)
                            .chain(root.max_size)
                        {
                            words.extend(&pack(l)[..2]);
                        }
                        assert_eq!(words.len(), 149);
                        for word in words {
                            output.write_all(&word.to_le_bytes()).unwrap();
                        }
                        count += 1;
                    }
                }
            }
        }
    }
    println!("{count} host and calculation cases");
}
