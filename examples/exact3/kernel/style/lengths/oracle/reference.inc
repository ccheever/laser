use exact_kernel_style::{
    style::{
        metrics as m,
        metrics::Column,
        relative as r,
        relative::Unit,
        scale,
        theme::{self, typeface as ty, Kind},
    },
    wire::codec::{Reader, Writer},
    *,
};
const COLS: [Column; 6] = [
    Column::Web,
    Column::Ios,
    Column::Mac,
    Column::Neutral,
    Column::Material,
    Column::Terminal,
];
const KINDS: [Kind; 7] = [
    Kind::Color,
    Kind::Length,
    Kind::Number,
    Kind::BoxShadow,
    Kind::TextShadow,
    Kind::Type,
    Kind::Family,
];
fn kind(unit: &Unit) -> (u32, u32) {
    match unit {
        Unit::Rem => (0, 0),
        Unit::Em => (1, 0),
        Unit::TextStyle(i) => (2, *i as u32),
        Unit::Hairline => (3, 0),
        Unit::Ramp(i) => (4, *i as u32),
        Unit::TextStyleAtMost(i) => (5, *i as u32),
        Unit::Viewport(v) => (6, *v as u32),
        Unit::FontMath(_) => (7, 0),
    }
}
fn packed(p: Option<(Unit, f32)>) -> u64 {
    p.map_or(u64::MAX, |(u, n)| {
        let (t, id) = kind(&u);
        t as u64 | (id as u64) << 8 | (n.to_bits() as u64) << 32
    })
}
fn code<T>(v: Result<Option<T>, StyleValueError>) -> u32 {
    match v {
        Ok(None) => 0,
        Ok(Some(_)) => 1,
        Err(StyleValueError::WrongKind { expected, .. }) => match expected {
            "a length: a text style is a `font-size`" => 2,
            "a size of text: `-exact-hairline` is a width" => 3,
            "px: relative units are not built on this row" => 4,
            "no length: relative units are lengths" => 5,
            "a nonnegative length" => 6,
            _ => panic!("{expected}"),
        },
        Err(e) => panic!("{e:?}"),
    }
}
fn wire(bytes: &[u8], id: StyleId) -> ([u32; 4], Vec<u8>) {
    let mut style = StyleProps::default();
    style.mask.set(id);
    let mut reader = Reader::new(bytes);
    let result = r::wire::decode(&mut style, &mut reader);
    let (status, needed, available) = match result {
        Ok(()) => (1, 0, 0),
        Err(DecodeError::InvalidRelativeLength) => (0, 0, 0),
        Err(DecodeError::Truncated { needed, available }) => (4, needed as u32, available as u32),
        Err(e) => panic!("{e:?} {bytes:?}"),
    };
    let mut writer = Writer::new();
    r::wire::encode(&style.relative, &mut writer);
    (
        [status, reader.position() as u32, needed, available],
        writer.into_vec(),
    )
}
fn supply(s: &str) -> Option<String> {
    match s {
        "space.md" => Some(" 4px + 2px ".into()),
        "space.lg" => Some("calc(1px + 3px)".into()),
        "space.xl" => None,
        "radius.sm" => Some(" 9px ".into()),
        "scale" => Some(" 40% ".into()),
        _ => scale::of(s, Column::Web).map(scale::css),
    }
}
fn joined(s: &str, mode: u32, requests: &mut Vec<String>) -> Option<String> {
    let mut lookup = |w: &str| {
        requests.push(w.to_string());
        supply(w)
    };
    match mode {
        0 => scale::substitute_with(s, &mut lookup),
        1 => theme::math_with(s, &mut lookup),
        _ => scale::fold_lengths(s, &mut lookup),
    }
}
