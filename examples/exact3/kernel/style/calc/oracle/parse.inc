pub(crate) fn names_math(text: &str) -> bool {
    super::bridge::input(text).is_some_and(|s| laser_style::ks_calc_top(s).unwrap() != 0)
}
pub(crate) fn is_env(text: &str) -> bool {
    super::bridge::input(text).is_some_and(|s| laser_style::ks_calc_top(s).unwrap() == 9)
}

pub(super) fn why_code(code: u32) -> Refused {
    use refusal::*;
    use EnvRefusal::*;
    let reasons = [
        RELATIVE,
        UNITLESS,
        NOT_A_LENGTH,
        FUNCTION,
        VAR,
        VAR_FALLBACK,
        NONE,
        CLAMP_ARITY,
        EMPTY,
        SPACING,
        PRODUCT,
        SYNTAX,
        TOP_SUM,
        DEPTH,
        SIZE,
        FALLBACK,
        RELATIVE_FALLBACK,
        TOO_LONG,
    ];
    let env = [IndexCount, IndexForm, IndexRange, UnknownVariable, Unlinked];
    match code {
        33..=37 => Refused::Env(env[code as usize - 33]),
        49..=53 => Refused::Comparison(env[code as usize - 49].reason()),
        1..=18 => Refused::Comparison(reasons[code as usize - 1]),
        _ => Refused::Comparison(SYNTAX),
    }
}
pub fn parse(text: &str) -> Result<Option<Dimension>, Refused> {
    let source = super::bridge::input(text).ok_or_else(|| why_code(18))?;
    let mut size = 64;
    loop {
        let mut d = laser_style::KsDimension::default();
        let mut tree = vec![0; size];
        let result = laser_style::ks_calc_author(
            source,
            env::linked(),
            &mut vec![0; size],
            &mut vec![0; size * 4 + 4],
            &mut tree,
            &mut d,
        )
        .unwrap();
        if result == u32::MAX as u64 {
            size = super::bridge::grow(size);
            continue;
        }
        if result == 64 {
            return Ok(None);
        }
        if result >> 32 == 0 {
            return Err(why_code(result as u32));
        }
        let x = f32::from_bits(d.aBits);
        let edge = || env::Edge::ALL[d.edge as usize];
        let kind = d.kind as usize;
        return Ok(Some(match d.tag {
            2 => Dimension::Points(x),
            3 => Dimension::Percent(x),
            4 => Dimension::Calc(x, f32::from_bits(d.bBits)),
            5 => Dimension::Env(edge(), x),
            6 => Dimension::Region(env::Region::ALL[kind], edge(), x),
            7 => Dimension::Segment(
                env::SegmentVar::ALL[kind],
                d.x.try_into().unwrap(),
                d.y.try_into().unwrap(),
                x,
            ),
            8 => Dimension::Viewport(ViewportUnit::ALL[kind], x),
            9 => {
                let pairs = &tree[..2 * (result >> 32) as usize];
                Dimension::Compare(super::Comparison::intern(super::bridge::unpack(
                    &mut pairs.chunks_exact(2),
                )))
            }
            _ => unreachable!(),
        }));
    }
}
pub(crate) fn font_length(text: &str, id: crate::StyleId) -> Option<super::Comparison> {
    let mode = if id == crate::StyleId::LineHeight {
        6
    } else {
        2
    };
    super::bridge::parsed(text, mode)
        .ok()
        .map(super::Comparison::intern)
}
pub(crate) fn grid(text: &str, canonical: bool) -> Option<super::Comparison> {
    super::bridge::parsed(text, if canonical { 7 } else { 1 })
        .ok()
        .map(super::Comparison::intern)
}
pub(super) fn tree(text: &str) -> Option<Node> {
    super::bridge::parsed(text, 0).ok()
}
pub(super) fn owner_tree(text: &str, bind_keyboard: bool) -> Option<Node> {
    let source = super::bridge::input(text)?;
    let mut size = 64;
    loop {
        let mut tree = vec![0; size];
        let result = laser_style::ks_calc_bound_owner(
            source,
            bind_keyboard,
            env::linked(),
            &mut vec![0; size],
            &mut vec![0; size * 4 + 4],
            &mut tree,
        )
        .unwrap();
        if result == u32::MAX as u64 {
            size = super::bridge::grow(size);
            continue;
        }
        let n = (result >> 32) as usize;
        return (n != 0).then(|| super::bridge::unpack(&mut tree[..2 * n].chunks_exact(2)));
    }
}

pub fn nonnegative_row(style: crate::StyleId) -> bool {
    laser_style::ks_style_calc_parse_nonnegative_row(style as u32).unwrap()
}
pub(crate) fn signed(
    style: crate::StyleId,
    value: Dimension,
    math: bool,
) -> Result<Dimension, crate::StyleValueError> {
    let mut tree = vec![];
    let (tag, bits) = match &value {
        Dimension::Points(v) => (2, v.to_bits()),
        Dimension::Percent(v) => (3, v.to_bits()),
        Dimension::Viewport(_, v) => (8, v.to_bits()),
        Dimension::Compare(c) => {
            if let Some(n) = c.node() {
                tree = super::bridge::flattened(n)
            }
            (9, 0)
        }
        _ => (0, 0),
    };
    match laser_style::ks_calc_signed(style as u32, tag, bits, math, value.is_finite(), &tree)
        .unwrap()
    {
        0 => Ok(value),
        1 => Ok(match value {
            Dimension::Percent(_) => Dimension::Percent(0.),
            Dimension::Viewport(unit, _) => Dimension::Viewport(unit, 0.),
            _ => Dimension::Points(0.),
        }),
        2 => Err(crate::StyleValueError::WrongKind {
            style,
            expected: "nonnegative length or percentage (a negative calc() clamps to 0)",
        }),
        _ => Err(crate::StyleValueError::WrongKind {
            style,
            expected: "nonnegative finite length or percentage",
        }),
    }
}
pub(super) fn is_keyword(text: &str, word: &str) -> bool {
    let Some(s) = super::bridge::input(text) else {
        return false;
    };
    let Some(w) = super::bridge::input(word) else {
        return false;
    };
    laser_style::ks_calc_keyword(s, w).unwrap()
}
pub(crate) fn substitutes(text: &str) -> Result<bool, Refused> {
    let s = super::bridge::input(text).ok_or_else(|| why_code(18))?;
    match laser_style::ks_calc_fallback(s, env::linked()).unwrap() {
        0 => Ok(false),
        64 => Ok(true),
        code => Err(why_code(code)),
    }
}
