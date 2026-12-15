pub fn inset_rgba(rgba: u32, shadowed: bool) -> u32 {
    ce_bindings::ce_inset_rgba(rgba, shadowed).unwrap()
}

#[derive(Clone, Copy)]
struct Color(u32);

fn inset_color(color: Option<Color>, shadowed: bool) -> Color {
    Color(inset_rgba(color.map_or(exact_schema::metrics::INSET_CURRENT_RGBA, |c| c.0), shadowed))
}

