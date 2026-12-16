pub(crate) fn names_math(text: &str) -> bool {
    laser_style::ks_calc_top(text.as_bytes()).unwrap() != 0
}
pub(crate) fn is_env(text: &str) -> bool {
    laser_style::ks_calc_top(text.as_bytes()).unwrap() == 9
}

fn why_code(code: u32) -> Refused {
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
    match super::bridge::parsed(text, 5, true) {
        Ok(n) => Ok(Some(super::dimension(n))),
        Err(64) => Ok(None),
        Err(e) => Err(why_code(e)),
    }
}
pub(crate) fn font_length(text: &str, id: crate::StyleId) -> Option<super::Comparison> {
    let mode = if id == crate::StyleId::LineHeight { 6 } else { 2 };
    super::bridge::parsed(text, mode, true).ok().map(super::Comparison::intern)
}
pub(crate) fn grid(text: &str, canonical: bool) -> Option<super::Comparison> {
    let tree = super::bridge::parsed(text, 1, !canonical).ok()?;
    if canonical && !super::wire::within_author_limits(&tree) {
        return None;
    }
    Some(super::Comparison::intern(tree))
}
pub(super) fn tree(text: &str) -> Option<Node> {
    super::bridge::parsed(text, 0, false).ok()
}
pub(super) fn owner_tree(text: &str, bind_keyboard: bool) -> Option<Node> {
    super::bridge::parsed(text, laser_style::ks_calc_owner_mode(bind_keyboard).unwrap(), true).ok()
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
                tree = super::bridge::flattened(n, None)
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
    laser_style::ks_calc_keyword(text.as_bytes(), word.as_bytes()).unwrap()
}
pub(crate) fn substitutes(text: &str) -> Result<bool, Refused> {
    match laser_style::ks_calc_fallback(text.as_bytes(), env::linked()).unwrap() {
        0 => Ok(false),
        64 => Ok(true),
        code => Err(why_code(code)),
    }
}
