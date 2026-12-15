use exact_core::{
    layout_seam::eligibility::*,
    style_ir::{StylePropId as P, StyleValue as V},
};
pub fn collect() {
    let mut cases = Vec::new();
    for k in 0..128u8 {
        let kind = BoxKind {
            plain_text: false,
            text: k & 1 != 0,
            button: k & 2 != 0,
            button_box: k & 4 != 0,
            control: k & 8 != 0,
            field: k & 16 != 0,
            image: k & 32 != 0,
            metadata: k & 64 != 0,
        };
        let inputs = [
            ("z", Some(false), None),
            (
                "prop.imageSource",
                Some(true),
                Some((P::APPEARANCE, Some(V::Keyword(1)))),
            ),
            ("z", Some(false), None),
            ("prop.imageSource", Some(false), None),
            ("prop.imageSource", Some(false), None),
            ("z", Some(true), None),
            ("z", None, None),
        ];
        let mut gaps = vec![];
        BoxStyle::inspect(
            kind,
            k & 8 != 0,
            inputs
                .into_iter()
                .map(|(name, computed, style)| BindingUse {
                    name,
                    computed,
                    style,
                    computed_block_offset: false,
                    text: style.is_some(),
                    written: true,
                }),
            |g| {
                gaps.push(match g.as_str() {
                    "style-binding.duplicate-computed" => 1,
                    "layout.native-control-size" => 2,
                    "prop.text.non-text-node" => 3,
                    "prop.imageSource.non-image-node" => 4,
                    "layout.image-paint-order" => 5,
                    _ => panic!("{g}"),
                })
            },
        );
        cases.push(gaps.len() as u8);
        cases.extend(gaps);
    }
    std::fs::write("bindings.bin", cases).unwrap();
}
