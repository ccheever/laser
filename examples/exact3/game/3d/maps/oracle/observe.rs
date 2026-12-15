mod text;
use exact_game_core::data::{self, Replaced};
include!("surface.rs");
fn main() {
    let src = crate::text::shader!("lit.wgsl").to_owned();
    let mut result = src.clone();
    material_text(&mut result);
    let mut data = Vec::new();
    for text in [src.as_str(),crate::text::shader!("model.wgsl"),crate::text::shader!("model_sampling.wgsl"),result.as_str()] {
        data.extend((text.len() as u32).to_le_bytes());
        data.extend(text.as_bytes());
    }
    std::fs::write("material.bin",data).unwrap();
}
