use crate::generated::PositionType;
use crate::style::Dimension;

// Materialize the requested typed carriers. K chooses the row IDs,
// values, masks, order, presence and template termination.
fn initial(slot: u32, weight: u16, leading: Option<f32>) -> StyleProps {
    let mut s = StyleProps::default();
    for pos in 0.. {
        let row = k::ks_tree_initial(
            slot,
            pos,
            u32::from(weight),
            leading.is_some(),
            leading.unwrap_or_default().to_bits(),
        )
        .unwrap();
        if row.tag == 0 {
            break;
        }
        let id = StyleId::from_bit(row.payload).unwrap();
        let bits = row.bits as u32;
        let px = f32::from_bits(bits);
        let role = ColorValue::Role(bits as u8);
        let dim = Dimension::Points(px);
        match (row.tag, id) {
            (1, _) => {}
            (2, StyleId::BackgroundColor) => s.background_color = Some(role),
            (2, StyleId::TextColor) => s.text_color = role,
            (2, StyleId::BorderColorTop) => s.border_color_top = Some(role),
            (2, StyleId::BorderColorBottom) => s.border_color_bottom = Some(role),
            (3, StyleId::MinHeight) => s.min_height = dim,
            (3, StyleId::Top) => s.top = dim,
            (3, StyleId::PaddingTop) => s.padding_top = dim,
            (3, StyleId::PaddingRight) => s.padding_right = dim,
            (3, StyleId::PaddingBottom) => s.padding_bottom = dim,
            (3, StyleId::PaddingLeft) => s.padding_left = dim,
            (3, StyleId::BorderRadiusTopLeft) => s.border_radius_top_left = dim,
            (3, StyleId::BorderRadiusTopRight) => s.border_radius_top_right = dim,
            (3, StyleId::BorderRadiusBottomRight) => s.border_radius_bottom_right = dim,
            (3, StyleId::BorderRadiusBottomLeft) => s.border_radius_bottom_left = dim,
            (4, StyleId::BorderWidthTop) => s.border_width_top = px,
            (4, StyleId::BorderWidthBottom) => s.border_width_bottom = px,
            (5, StyleId::BorderStyleTop) => {
                s.border_style_top = BorderStyle::from_wire(bits as u8).unwrap()
            }
            (5, StyleId::BorderStyleBottom) => {
                s.border_style_bottom = BorderStyle::from_wire(bits as u8).unwrap()
            }
            (5, StyleId::PositionType) => {
                s.position_type = PositionType::from_wire(bits as u8).unwrap()
            }
            (5, StyleId::TextAlign) => s.text_align = TextAlign::from_wire(bits as u8).unwrap(),
            (5, StyleId::WhiteSpace) => s.white_space = WhiteSpace::from_wire(bits as u8).unwrap(),
            (6, StyleId::FontWeight) => s.font_weight = bits as u16,
            (7, StyleId::LineHeight) => s.line_height = LineHeight::Normal,
            (8, StyleId::LineHeight) => s.line_height = LineHeight::Number(px),
            _ => unreachable!(),
        }
        s.mask.set(id);
    }
    s
}

fn platform(slot: u32) -> &'static StyleProps {
    static CARRIERS: [OnceLock<StyleProps>; 11] = [const { OnceLock::new() }; 11];
    CARRIERS[slot as usize].get_or_init(|| initial(slot, 0, None))
}

static TEXT_STYLE_STARTS: LazyLock<Vec<[StyleProps; 4]>> = LazyLock::new(|| {
    TEXT_STYLES
        .iter()
        .map(|style| std::array::from_fn(|col| initial(4, style.weights[col], style.leadings[col])))
        .collect()
});
