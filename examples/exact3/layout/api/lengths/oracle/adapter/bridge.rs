#![allow(dead_code)]
use crate::*;
type U = LayoutUnit;
pub fn raw(v: U) -> u32 {
    v.raw() as u32
}
pub fn unit(n: u32) -> U {
    U::from_raw(n as i32)
}
pub fn opt(v: Option<U>) -> [u32; 2] {
    [v.is_some() as u32, raw(v.unwrap_or_default())]
}
pub fn optional(d: &[u32]) -> Option<U> {
    (d[0] != 0).then(|| unit(d[1]))
}
pub fn diag(v: UnitDiagnostic) -> u32 {
    match v {
        UnitDiagnostic::NanInput => 1,
        UnitDiagnostic::NeedsIntrinsicSize => 7,
        _ => unreachable!(),
    }
}
pub fn check(v: u32) -> Result<(), UnitDiagnostic> {
    match v {
        0 => Ok(()),
        1 => Err(UnitDiagnostic::NanInput),
        7 => Err(UnitDiagnostic::NeedsIntrinsicSize),
        _ => unreachable!(),
    }
}
pub fn split(x: u64) -> [u32; 2] {
    [x as u32, (x >> 32) as u32]
}
pub fn bits(x: f64) -> [u32; 2] {
    split(if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    })
}
pub fn wide(d: &[u32]) -> u64 {
    d[0] as u64 | (d[1] as u64) << 32
}
pub fn float(d: &[u32]) -> f64 {
    f64::from_bits(wide(d))
}
pub fn percent(p: AuthoredPercentage) -> [u32; 3] {
    [p.coeff_lo, p.coeff_hi, p.exponent as u32]
}
pub fn decimal(d: &[u32]) -> AuthoredPercentage {
    AuthoredPercentage {
        coeff_lo: d[0],
        coeff_hi: d[1],
        exponent: d[2] as i32,
    }
}
pub fn expr(e: CalcExpression) -> Vec<u32> {
    let mut a = bits(e.px).to_vec();
    a.extend(bits(e.fraction));
    a.extend(percent(e.percent));
    a
}
pub fn expression(d: &[u32]) -> CalcExpression {
    CalcExpression {
        px: float(d),
        fraction: float(&d[2..]),
        percent: decimal(&d[4..]),
    }
}
pub fn rows(src: &mut Vec<u32>, table: &CalcTable) {
    src.extend(table.expressions.iter().copied().flat_map(expr))
}
pub fn len(v: LengthValue) -> [u32; 5] {
    use LengthValue::*;
    match v {
        Auto => [0; 5],
        Px(x) => [1, x.to_bits(), 0, 0, 0],
        Percent(x) => [2, x.to_bits(), 0, 0, 0],
        AuthoredPercent(p) => {
            let [a, b, c] = percent(p);
            [3, 0, a, b, c]
        }
        Calc(id) => [4, id.0, 0, 0, 0],
        Keyword(k) => [5, k as u32, 0, 0, 0],
    }
}
pub fn length(d: &[u32]) -> LengthValue {
    use LengthValue::*;
    use SizeKeyword::*;
    match d[0] {
        0 => Auto,
        1 => Px(f32::from_bits(d[1])),
        2 => Percent(f32::from_bits(d[1])),
        3 => AuthoredPercent(decimal(&d[2..])),
        4 => Calc(CalcId(d[1])),
        5 => Keyword([MinContent, MaxContent, FitContent, Stretch, Content][d[1] as usize]),
        _ => unreachable!(),
    }
}
pub fn lengths<const N: usize>(
    values: [LengthValue; N],
    bases: [Option<U>; N],
    table: &CalcTable,
) -> Vec<u32> {
    let mut a = vec![20, table.compare.is_some() as u32, N as u32];
    for (v, b) in values.into_iter().zip(bases) {
        a.extend(len(v));
        a.extend(opt(b))
    }
    rows(&mut a, table);
    a
}
pub fn geom(
    tag: u32,
    v: [LengthValue; 4],
    b: [Option<U>; 2],
    w: Writing,
    axis: usize,
    trim: [bool; 4],
    edges: U,
    table: &CalcTable,
) -> Vec<u32> {
    let mut a = vec![tag, table.compare.is_some() as u32];
    for o in b {
        a.extend(opt(o))
    }
    let mask = trim
        .into_iter()
        .enumerate()
        .fold(0, |m, (i, b)| m | ((b as u32) << i));
    a.extend([
        w.mode as u32,
        w.direction as u32,
        axis as u32,
        mask,
        raw(edges),
    ]);
    a.extend(v.into_iter().flat_map(len));
    rows(&mut a, table);
    a
}
pub fn align(v: GridAlignment) -> [u32; 3] {
    use GridAlignment::*;
    match v {
        Standard(a) => [0, a as u32, 0],
        Safe(a) => [1, a as u32, 0],
        SelfStart { safe } => [2, 0, safe as u32],
        SelfEnd { safe } => [3, 0, safe as u32],
        Left { safe } => [4, 0, safe as u32],
        Right { safe } => [5, 0, safe as u32],
    }
}
pub fn alignment(d: &[u32]) -> GridAlignment {
    use AlignSelf::*;
    use GridAlignment::*;
    let a = [
        Auto,
        Normal,
        Stretch,
        Start,
        End,
        FlexStart,
        FlexEnd,
        Center,
        Baseline,
        LastBaseline,
    ][d[1] as usize];
    let safe = d[2] != 0;
    [
        Standard(a),
        Safe(a),
        SelfStart { safe },
        SelfEnd { safe },
        Left { safe },
        Right { safe },
    ][d[0] as usize]
}
pub fn aligned(s: &BoxStyle, axis: usize) -> Vec<u32> {
    let mut a = vec![26];
    a.extend(align(s.grid_item.justify_self));
    a.extend(align(s.grid_item.align_self));
    a.extend([s.align_self as u32, axis as u32]);
    a
}
pub fn props(p: &TextProperties) -> Vec<u32> {
    let mut a = len(p.indent.amount).to_vec();
    a.extend([p.indent.hanging as u32, p.indent.each_line as u32]);
    a.extend(match p.tab_size {
        None => [0; 3],
        Some(TabSize::Spaces(x)) => [1, 0, x.to_bits()],
        Some(TabSize::Length(x)) => [1, 1, raw(x)],
    });
    a.extend([
        p.transform.case as u32,
        p.transform.full_width as u32,
        p.transform.full_size_kana as u32,
        p.line_height_number.is_some() as u32,
        p.line_height_number.unwrap_or_default().to_bits(),
    ]);
    a
}
pub fn properties(d: &[u32]) -> TextProperties {
    let indent = TextIndent {
        amount: length(d),
        hanging: d[5] != 0,
        each_line: d[6] != 0,
    };
    let tab_size = match (d[7], d[8]) {
        (0, _) => None,
        (_, 0) => Some(TabSize::Spaces(f32::from_bits(d[9]))),
        _ => Some(TabSize::Length(unit(d[9]))),
    };
    let transform = TextTransform {
        case: [
            TextCase::None,
            TextCase::Uppercase,
            TextCase::Lowercase,
            TextCase::Capitalize,
            TextCase::MathAuto,
        ][d[10] as usize],
        full_width: d[11] != 0,
        full_size_kana: d[12] != 0,
    };
    TextProperties {
        indent,
        tab_size,
        transform,
        line_height_number: (d[13] != 0).then(|| f32::from_bits(d[14])),
    }
}
pub fn text(tag: u32, p: &TextProperties) -> Vec<u32> {
    let mut v = vec![tag];
    v.extend(props(p));
    v
}
pub fn refusal(p: &TextProperties, s: &TextStyle, w: Option<Writing>) -> Vec<u32> {
    let mut v = text(33, p);
    let x = w.unwrap_or_default();
    v.extend([
        s.line_height.is_some() as u32,
        w.is_some() as u32,
        x.mode as u32,
        x.direction as u32,
    ]);
    v
}
pub fn prop(n: u32) -> Option<&'static str> {
    [
        None,
        Some("text-transform"),
        Some("text-indent"),
        Some("tab-size"),
        Some("line-height"),
    ][n as usize]
}
pub fn prop_code(p: Option<&str>) -> u32 {
    (0..5).find(|&n| prop(n) == p).unwrap()
}
pub fn status(d: &[u32]) -> Result<(), LayoutRefusal> {
    if let Some(name) = prop(d[0]) {
        return Err(LayoutRefusal::UnlinkedSolver(name));
    }
    check(d[1])?;
    Ok(())
}
pub fn refused<T>(v: &Result<T, LayoutRefusal>) -> [u32; 2] {
    match v {
        Ok(_) => [0, 0],
        Err(LayoutRefusal::UnlinkedSolver(p)) => [prop_code(Some(p)), 0],
        Err(LayoutRefusal::InvalidLength(e)) => [0, diag(*e)],
        _ => unreachable!(),
    }
}
pub fn style(tag: u32, s: &TextStyle) -> Vec<u32> {
    let mut a = vec![tag];
    if let Some(p) = &s.properties {
        a.extend(props(&p.0.values))
    } else {
        a.extend([0; 15])
    }
    a.push(s.font.size.to_bits());
    a.extend(opt(s.line_height));
    a.push(s.properties.is_some() as u32);
    a
}
pub fn set(s: &TextStyle, value: LineHeightValue, table: &CalcTable) -> Vec<u32> {
    let mut a = style(40, s);
    match value {
        LineHeightValue::Normal => a.extend([0; 7]),
        LineHeightValue::Number(n) => {
            a.extend([1, n.to_bits()]);
            a.extend([0; 5])
        }
        LineHeightValue::Length(v) => {
            a.extend([2, 0]);
            a.extend(len(v))
        }
    }
    a.push(table.compare.is_some() as u32);
    rows(&mut a, table);
    a
}
pub fn keyword(k: SizeKeyword, s: MinMaxSizes, b: Option<U>) -> Vec<u32> {
    let mut v = vec![30, k as u32, raw(s.min_content), raw(s.max_content)];
    v.extend(opt(b));
    v
}
pub fn key_defaults(k: SizeKeyword) -> Vec<u32> {
    keyword(
        k,
        MinMaxSizes {
            min_content: U::ZERO,
            max_content: U::ZERO,
        },
        None,
    )
}
pub fn indent(p: &TextProperties, b: Option<U>, c: Option<&CalcTable>) -> Vec<u32> {
    let mut v = text(34, p);
    v.extend(opt(b));
    v.push(c.is_some_and(|t| t.compare.is_some()) as u32);
    if let Some(t) = c {
        rows(&mut v, t)
    }
    v
}
