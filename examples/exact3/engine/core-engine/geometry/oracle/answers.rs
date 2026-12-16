mod dimensions {
    use exact_core::{CoreFault,layout_seam::{LayoutRefusalKey,Constraints},style_ir::BodyFont};
    use exact_engine_api::Viewport;
    // STOCK_SAMPLE
}

fn dimensions(v: &[u32]) -> [u32;4] {
    use exact_core::layout_seam::LayoutRefusalKey;
    let value = Viewport { width:f32::from_bits(v[7]), height:f32::from_bits(v[8]), font:f32::from_bits(v[9]) };
    match dimensions::sample(value) {
        Ok(Some((space, body))) => [0, space.width as u32, space.height as u32, body.points().to_bits()],
        Ok(None) => [1,99,99,99],
        Err(LayoutRefusalKey::FontRange) => [2,99,99,99],
        _ => panic!("unexpected dimension refusal")
    }
}
