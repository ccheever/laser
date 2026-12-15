extern crate web_sanitize_k;
use web_sanitize_k::{ct, k};

fn main() {
    let mut dst = [0; 1024];
    for (i, name) in [
        "DYNAMIC_SVG_CORE_TAGS",
        "DYNAMIC_SVG_LOCAL_DEFS_TAGS",
        "MATHML_CORE_TAGS",
    ]
    .iter()
    .enumerate()
    {
        let n = k::web_sanitize_table(i as u32, &mut dst).unwrap();
        let tags: Vec<_> = std::str::from_utf8(&dst[..n as usize])
            .unwrap()
            .split(',')
            .collect();
        println!("pub const {name}: &[&str] = &{tags:?};");
    }
    let n = ct::ct_raster_pattern(&mut dst).unwrap();
    let pattern = std::str::from_utf8(&dst[..n as usize]).unwrap();
    println!("pub const RASTER_DATA_IMAGE_PATTERN: &str = {pattern:?};");
}
