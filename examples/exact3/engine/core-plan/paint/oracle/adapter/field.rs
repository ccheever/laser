use crate::paint_ffi as k;
use PaintField::*;

pub(super) fn decode(packed: u32) -> Option<PaintField> {
    let side = (packed >> 8) as usize;
    Some(match packed & 255 {
        0 => Background,
        1 => ObjectFit,
        2 => SymbolRendering,
        3 => SymbolPalette,
        4 => Tint,
        5 => Shadows,
        6 => Gradient,
        7 => ZIndex,
        8 => Opacity,
        9 => PressHaptic,
        10 => ForegroundBlur,
        11 => Fill,
        12 => Stroke,
        13 => Translate,
        14 => TranslatePercent,
        15 => TranslateZ,
        16 => Scale,
        17 => Transition,
        18 => TransformOrigin,
        19 => ColorScheme,
        20 => AccentColor,
        21 => CaretColor,
        22 => GlassTint,
        23 => ScrollEdgeEffect,
        24 => PressOpacity,
        25 => PressOpacityTo,
        26 => PressScale,
        27 => PressBackgroundColor,
        28 => Animation,
        29 => ExitAnimation,
        30 => ScrollEdgeHidden,
        31 => Border(side),
        32 => Corner(side),
        _ => return None,
    })
}
pub fn field(name: &str) -> Option<PaintField> {
    decode(k::cp_field(name.as_bytes()).unwrap())
}
impl PaintField {
    pub fn supports_open_scalar(self) -> bool {
        k::cp_paint_field_supports_open_scalar(encode(self) & 255).unwrap()
    }
}
pub(super) fn encode(field: PaintField) -> u32 {
    match field {
        Background => 0,
        ObjectFit => 1,
        SymbolRendering => 2,
        SymbolPalette => 3,
        Tint => 4,
        Shadows => 5,
        Gradient => 6,
        ZIndex => 7,
        Opacity => 8,
        PressHaptic => 9,
        ForegroundBlur => 10,
        Fill => 11,
        Stroke => 12,
        Translate => 13,
        TranslatePercent => 14,
        TranslateZ => 15,
        Scale => 16,
        Transition => 17,
        TransformOrigin => 18,
        ColorScheme => 19,
        AccentColor => 20,
        CaretColor => 21,
        GlassTint => 22,
        ScrollEdgeEffect => 23,
        PressOpacity => 24,
        PressOpacityTo => 25,
        PressScale => 26,
        PressBackgroundColor => 27,
        Animation => 28,
        ExitAnimation => 29,
        ScrollEdgeHidden => 30,
        Border(i) => 31 | (i as u32) << 8,
        Corner(i) => 32 | (i as u32) << 8,
    }
}
