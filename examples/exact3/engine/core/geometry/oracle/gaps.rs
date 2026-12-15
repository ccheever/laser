use exact_core::{
    layout_seam::eligibility::*,
    style_ir::{Display, StylePropId as P, StyleValue as V},
};
pub fn collect() {
    let mut data = (0..128)
        .map(|p| viewport_edge(P(p)) as u8)
        .collect::<Vec<_>>();
    for columns in [0, 1, 4096, 4097] {
        for display in [Display::Block, Display::Flex, Display::None, Display::Grid] {
            for position in 0..3 {
                for align in 0..9 {
                    let mut boxes = [BoxStyle::default(), BoxStyle::default()];
                    boxes[0].apply(P::DISPLAY, V::Display(display));
                    boxes[1].apply(P::POSITION, V::Keyword(position));
                    boxes[1].apply(P::ALIGN_SELF, V::Keyword(align));
                    let mut keys = vec![];
                    solver_gaps(
                        &boxes,
                        |i| (i == 1).then_some(0),
                        |_| Some(columns),
                        |k| {
                            keys.push(match k {
                                "layout.positioned-block-alignment" => 2,
                                "layout.grid-track-limit" => 3,
                                _ => unreachable!(),
                            })
                        },
                    );
                    data.extend((columns as u32).to_le_bytes());
                    data.extend([display as u8, position as u8, align as u8, keys.len() as u8]);
                    data.extend(keys);
                }
            }
        }
    }
    std::fs::write("gaps.bin", data).unwrap();
}
