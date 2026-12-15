fn generation_words(g: &Generation, ring: Option<(u32, u32)>) -> [u32; 19] {
    let end = g.until.unwrap_or(Tick(0)).0;
    let (base, len) = ring.unwrap_or_default();
    [
        g.effect.0,
        g.burst as u32,
        g.since.0 as u32,
        (g.since.0 >> 32) as u32,
        g.phase as u32,
        end as u32,
        (end >> 32) as u32,
        g.until.is_some() as u32,
        g.seed.unwrap_or_default(),
        g.density.to_bits(),
        g.extent.to_bits(),
        g.scale.to_bits(),
        u32::from_le_bytes(g.tint),
        g.layer as u32,
        g.key as u32,
        g.order_y as u32,
        base,
        len,
        g.seed.is_some() as u32,
    ]
}
fn particle_bytes(g: &Generation, owner: &Owner, ring: Option<(u32, u32)>) -> [u8; 96] {
    let (a, b, key): (u32, u32, &[u8]) = match owner {
        Owner::Entity(e) => (e.index, e.generation, &[]),
        Owner::Instance { scope, key } => (scope.0, scope.1, key),
    };
    let mut bytes = [0; 96];
    match crate::g2::g2_particle_bytes(&generation_words(g, ring), a, b, key, &mut bytes).unwrap() {
        0 => bytes,
        17 => refusal::particle("FX12", "look", "density", "use density in 0..1"),
        18 => refusal::particle(
            "FX12",
            "look",
            "extent/scale",
            "use finite nonnegative values",
        ),
        _ => unreachable!(),
    }
}
