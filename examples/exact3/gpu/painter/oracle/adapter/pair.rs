fn pair_source(tile: &BlurTile, canvas: [u32; 2], mask: Option<u32>) -> Vec<u32> {
    let rect = &tile.interior;
    let mut v = tile.halo_size.to_vec();
    v.extend([
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        tile.halo_left,
        tile.halo_top,
    ]);
    v.extend(canvas);
    v.extend([tile.radius, tile.tint.is_some() as u32]);
    v.extend(tile.tint.unwrap_or_default().map(f32::to_bits));
    v.extend([mask.is_some() as u32, mask.unwrap_or_default()]);
    v.extend(tile.weights.map(f32::to_bits));
    v
}
