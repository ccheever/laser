pub fn sample(w: f32, h: f32, font: f32) -> [u32; 4] {
    use exact_core::{layout_seam::Constraints, style_ir::BodyFont};
    let space = Constraints::from_points(w,h).unwrap();
    let size = BodyFont::at(font).unwrap().unwrap();
    [space.width as u32, space.height as u32, size.points().to_bits(), font.to_bits()]
}
