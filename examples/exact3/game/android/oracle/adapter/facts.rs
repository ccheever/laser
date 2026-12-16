use exact_game_host::{Refusal, ViewFacts};

pub fn facts_from_holder_pixels(
    width_px: u32,
    height_px: u32,
    density: f32,
    safe_px: [u32; 4],
) -> Result<ViewFacts, Refusal> {
    let [t, r, b, l] = safe_px;
    let f = crate::k::ga_facts(width_px, height_px, density, t, r, b, l).unwrap();
    let facts = ViewFacts {
        points: [f.x, f.y],
        scale: f.scale,
        safe: [f.top, f.right, f.bottom, f.left],
    };
    match f.status {
        0=>Ok(facts),
        1=>Err(Refusal("Android display density must be finite and positive".into())),
        2=>Err(Refusal("Android holder dimensions must lie within 1..=8192 pixels".into())),
        3=>Err(Refusal("supply finite positive view extents and scale, 1 to 8192 pixels per side and nonnegative insets".into())),
        4=>Err(Refusal(format!("holder pixels [{width_px}, {height_px}] at density {density} rounded to {:?}",facts.pixels()?))),
        _=>unreachable!()
    }
}
