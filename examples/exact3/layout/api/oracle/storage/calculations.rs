use exact_layout::{CalcExpression, CalcFunction, CalcTable, CalcValue, LayoutUnit, Rounding};

fn main() {
    let mut table = CalcTable::default();
    let px = |px| CalcExpression { px, ..Default::default() };
    let half = CalcExpression { fraction: 0.5, ..Default::default() };
    assert_eq!(table.insert(px(2.0)).0, 0);
    for f in [CalcFunction::Min, CalcFunction::Max, CalcFunction::Clamp] {
        let mut args = vec![CalcValue::from(px(2.0)), CalcValue::from(half)];
        if f == CalcFunction::Clamp {
            args.push(CalcValue::from(px(12.75)));
        }
        let id = table.insert_length(CalcValue::compare(f, args).unwrap()).unwrap();
        for basis in [-512, -1, 0, 1, 127, 128, 255, 256, 257, 640, 1632, 1633, 4096] {
            let raw = table.resolve(id, LayoutUnit::from_raw(basis), Rounding::NearestAway).unwrap();
            println!("{} {basis} {}", id.0, raw.raw());
        }
    }
}
