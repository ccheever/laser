mod baked;
mod lists;
mod ops;
mod plan;
use exact_core_plan::paint::*;
use PaintField::*;

fn encode(field: PaintField) -> u32 {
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
const NAMES:&str="background_color background_image box_shadow tint_color z_index filter press_haptic opacity symbol_rendering symbol_palette object_fit fill stroke translate translate_percent translate_z transform_origin transition layout_transition scale color_scheme accent_color caret_color glass_tint scroll_edge_effect press_opacity press_opacity_to press_scale press_background_color animation exit_animation scroll_edge_effect_hidden border_color_top border_color_right border_color_bottom border_color_left border_radius_top_left border_radius_top_right border_radius_bottom_right border_radius_bottom_left";

fn main() {
    #[cfg(paint_probe)]
    exact_core_plan::paint::audit::observe(plan::LINKS);
    lists::emit();
    ops::emit();
    baked::emit();
    plan::emit();
    let mut seed = 0x5eed_u32;
    let mut names = vec![
        "".to_owned(),
        "border_color_".into(),
        "border_radius_".into(),
        "margin_left".into(),
        "overflow_x".into(),
        "é".into(),
    ];
    for name in NAMES.split_whitespace() {
        names.push(name.into());
        names.push(format!("{name}_"));
        names.push(name[1..].into());
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut bad = name.as_bytes().to_vec();
        bad[seed as usize % name.len()] = b'!';
        names.push(String::from_utf8(bad).unwrap());
    }
    for name in names {
        let f = field(&name);
        println!(
            "field\t{name}\t{}\t{}",
            f.map_or(u32::MAX, encode),
            f.is_some_and(PaintField::supports_open_scalar)
        );
    }
}
