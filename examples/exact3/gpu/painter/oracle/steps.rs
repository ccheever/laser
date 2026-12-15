fn step_words(steps: &[Step], tiles: &[(BlurTile, Option<u32>)]) -> Vec<u32> {
    let mut result = Vec::with_capacity(steps.len() * 11);
    for step in steps {
        let mut r = [0; 11];
        match step {
            Step::Copy(rect) => {
                r[1] = rect.x;
                r[2] = rect.y;
            }
            Step::Draw(p, _, k, n, glyph) => {
                r[..5].copy_from_slice(&[1, *p, *n, *glyph as u32, k.is_some() as u32]);
                r[5..9].copy_from_slice(&k.unwrap_or_default().map(f32::to_bits));
            }
            Step::Blur(i) => {
                let (t, mask) = &tiles[*i];
                r[..5].copy_from_slice(&[
                    2,
                    *i as u32,
                    mask.is_some() as u32,
                    t.assemble.len() as u32,
                    t.saves.len() as u32,
                ]);
            }
        }
        result.extend(r)
    }
    result
}
