fn emit_draw(steps: &mut Vec<Step>, pipe: u32, rect: d::Rect, k: Option<[f32; 4]>, glyph: bool) {
    fn words(p: u32, r: &d::Rect, c: Option<[f32; 4]>, glyph: bool) -> [u32; 11] {
        let [a, b, d, e] = c.unwrap_or_default().map(f32::to_bits);
        [
            p,
            glyph as u32,
            r.x,
            r.y,
            r.width,
            r.height,
            c.is_some() as u32,
            a,
            b,
            d,
            e,
        ]
    }
    if let Some(Step::Draw(p, r, c, n, g)) = steps.last_mut()
        && gp_driver::gp_coalesce(&words(*p, r, *c, *g), &words(pipe, &rect, k, glyph)).unwrap()
    {
        *n += 1;
        return;
    }
    steps.push(Step::Draw(pipe, rect, k, 1, glyph));
}
