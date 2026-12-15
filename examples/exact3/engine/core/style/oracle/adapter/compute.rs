use super::*;
use named::LeadingKind as L;

fn materialize(f: &[u32; 232], ext: &[u32]) -> Result<ComputedStyle, CoreFault> {
    let mut s = ComputedStyle::default();
    s.font_size = f[0] as i32;
    s.text.precise_size = f[1];
    s.inherits = f[2] as u16;
    s.text.presence = f[3] as u8;
    s.text.weight = f[4] as u16;
    s.text.start.weight = f[5] as u16;
    s.text.start.weight_said = f[6] != 0;
    s.text.start.leading = f[7];
    s.text.start.leading_kind =
        [L::Fallback, L::Shorthand, L::Number, L::Points, L::Normal][f[8] as usize];
    s.text.alignment = f[9] as u8;
    s.text.face.family = f[10] as u16;
    s.text.face.slant = f[11] as u8;
    s.text.face.numeric = f[12] as u8;
    s.color = f[13];
    s.dark = f[14];
    s.direction = [Direction::Ltr, Direction::Rtl][f[15] as usize];
    s.appearance = f[16] as u8;
    s.opacity_u8 = f[17] as u8;
    s.named = f[18] != 0;
    s.inset_hidden = f[19] != 0;
    s.written = f[20] as u64 | (f[21] as u64) << 32;
    let get = |p: usize| k_values::value(f[20 + 4 * p..24 + 4 * p].try_into().unwrap());
    let a = |p: usize| f[21 + 4 * p];
    s.width = get(1);
    s.height = get(2);
    let StyleValue::Display(display) = get(6) else {
        unreachable!()
    };
    s.display = display;
    let StyleValue::FlexDirection(flex) = get(7) else {
        unreachable!()
    };
    s.flex_direction = flex;
    let StyleValue::Align(align) = get(8) else {
        unreachable!()
    };
    s.align = align;
    s.border = get(11);
    s.border_box = a(12) == 1;
    s.shrink_bits = a(13);
    s.position = a(14) as u8;
    s.relative = s.position != 0;
    s.insets = core::array::from_fn(|i| get(19 + i));
    s.wrap = a(23) as u16;
    s.gap = [get(24), get(25)];
    s.justify = a(26) as u16;
    s.align_content = a(27) as u16;
    s.padding = core::array::from_fn(|i| get(28 + i));
    s.limits = [[get(32), get(33)], [get(34), get(35)]];
    s.border_width = core::array::from_fn(|i| a(36 + i));
    s.border_style = core::array::from_fn(|i| a(40 + i) as u8);
    s.align_self = a(44) as u16;
    s.overflow = [a(45) as u16, a(46) as u16];
    s.grow_bits = a(47);
    s.flex_basis = get(48);
    s.margin = core::array::from_fn(|i| get(49 + i));
    s.tokens.try_reserve_exact(ext.len() / 5)?;
    for t in ext.chunks_exact(5) {
        s.tokens.push((
            t[0] as u16,
            (t[1] != 0).then(|| k_values::value(t[1..].try_into().unwrap())),
        ));
    }
    Ok(s)
}
pub(super) fn draft(
    site: &StyleSite,
    state: &SelectorState,
    inline: &InlineStyle,
    parent: Option<&ComputedStyle>,
    column: named::FontColumn,
    kind: crate::layout_seam::LayoutKind,
    body: BodyFont,
    work: &TokenWork,
    environment: Option<&crate::layout_seam::insets::Insets>,
    scale: u32,
) -> Result<ComputedStyle, CoreFault> {
    let input = wire::words(site.0.as_ref().map_or(&[], |ir| &ir.rules[..]))?;
    let mut live = Vec::new();
    live.try_reserve_exact(inline.0.len() * 11)?;
    for &(p, op) in &inline.0 {
        live.extend_from_slice(&[0, 0, p.into(), 0, 0]);
        live.extend_from_slice(&wire::operand_words(op));
    }
    let flags = state.hover as u32 | (state.focus as u32) << 1 | (state.last as u32) << 2;
    let mut attrs = Vec::new();
    attrs.try_reserve_exact(state.attrs.len())?;
    for &(k, v) in &state.attrs {
        attrs.push(k as u32 | (v as u32) << 16);
    }
    let mut base = Vec::new();
    let mut previous = [0; 24];
    if let Some(s) = parent {
        let t = s.text;
        previous[..16].copy_from_slice(&[
            s.font_size as u32,
            t.precise_size,
            s.inherits.into(),
            t.presence.into(),
            t.weight.into(),
            t.start.weight.into(),
            t.start.weight_said as u32,
            t.start.leading,
            t.start.leading_kind as u32,
            t.alignment.into(),
            t.face.family.into(),
            t.face.slant.into(),
            t.face.numeric.into(),
            s.color,
            s.dark,
            s.direction as u32,
        ]);
        previous[19] = s.inset_hidden as u32;
        base.try_reserve_exact(s.tokens.len() * 5)?;
        for &(id, v) in &s.tokens {
            base.push(id.into());
            base.extend_from_slice(&v.map_or([0; 4], k_values::words));
        }
    }
    let mut env = [0u32; 18];
    env[..6].copy_from_slice(&[
        column.index() as u32,
        column.k_link(),
        body.0.units as u32,
        body.0.precise,
        scale,
        kind as u32,
    ]);
    if let Some(e) = environment {
        env[6] = 2;
        env[7..11].copy_from_slice(&e.values.map(|n| n as u32));
    }
    env[11] = cfg!(exact_typography) as u32;
    let mut n = 12;
    let mut fields = [0u32; 232];
    let mut steps = [0u64; 1];
    let mut dst = Vec::new();
    let cap = base.len() + 5 * ((input.len() + live.len()) / 11 + 12);
    dst.try_reserve_exact(cap)?;
    dst.resize(cap, 0);
    loop {
        let r = core_k::core_style_compute(
            &input,
            &live,
            flags,
            &attrs,
            &env[..n],
            if parent.is_some() { &previous } else { &[] },
            &base,
            &mut fields,
            &mut dst,
            &mut steps,
        )
        .unwrap();
        match r >> 32 {
            13 => return Err(CoreFault::InvalidPlan),
            34 => {
                return Err(CoreFault::LayoutRefused(
                    crate::layout_seam::LayoutRefusalKey::FontRange,
                ))
            }
            35 => {
                let id = fields[22];
                let v = environment
                    .and_then(|e| e.font(id, body.points(), f32::from_bits(fields[23])))
                    .ok_or(MalformedStyle)?;
                let flags = v.reads_parent as u32
                    | (v.reads_viewport as u32) << 4
                    | (v.reads_root as u32) << 5;
                env[n..n + 3].copy_from_slice(&[id, v.points.to_bits(), flags]);
                n += 3;
            }
            _ => {
                let len = wire::result(r)?;
                #[cfg(debug_assertions)]
                work.0.set(work.0.get() + steps[0]);
                return materialize(&fields, &dst[..len]);
            }
        }
    }
}
