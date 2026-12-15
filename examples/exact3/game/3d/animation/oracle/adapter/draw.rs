use super::*;
use g3_native as k;

#[cfg(not(exact_baked_shaders))]
pub(super) fn text(text: &mut String) {
    let deform = crate::text::shader!("animate.wgsl");
    let mut scratch = vec![0; text.len() + 2048];
    let mut other = vec![0; scratch.len()];
    let mut dst = vec![0; scratch.len() * 4 + deform.len()];
    let n = k::g3_animation_shader(
        text.as_bytes(),
        deform.as_bytes(),
        &mut dst,
        &mut scratch,
        &mut other,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    *text = String::from_utf8(dst).unwrap();
}

pub(super) fn fragment(entry: &str, cull: bool) -> String {
    let mut buf = vec![0; entry.len() + 15];
    let n = k::g3_animation_fragment(entry.as_bytes(), cull, &mut buf).unwrap();
    assert_ne!(n, u32::MAX);
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}

pub(super) fn frame(p: &mut Palettes, at: &FrameAt, out: &mut FrameData<'_>) {
    upload::frame(p, at, out);
}
pub(super) fn report(
    p: &mut Palettes,
    handle: u64,
    part: usize,
    posed: &Posed<'_>,
    at: (Option<ViewId>, (Tick, f32)),
    view: &ViewMath,
) -> Option<Option<Placed>> {
    report_at(p, handle, part, posed, at, view, Matrix::of(posed.pose))
}
pub(super) fn report_at(
    p: &mut Palettes,
    handle: u64,
    part: usize,
    posed: &Posed<'_>,
    at: (Option<ViewId>, (Tick, f32)),
    view: &ViewMath,
    world: Matrix,
) -> Option<Option<Placed>> {
    let slot = p.models.binary_search_by_key(&handle, |m| m.handle).ok()?;
    p.models[slot].record.as_ref()?;
    let i = p.find(at.0, posed.owner);
    if let Some(i) = i {
        p.evaluate(i, at.1);
    }
    let m = &p.models[slot];
    let rows = i
        .and_then(|i| p.instances[i].as_ref())
        .map_or(&m.rest, |s| &s.rows);
    let mut camera = [0u32; 26];
    camera[..16].copy_from_slice(&view.matrix().map(f32::to_bits));
    camera[16..20].copy_from_slice(&view.viewport());
    let mut bounds = [0.; 5];
    p.scratch.report.clear();
    for row in rows {
        p.scratch.report.extend_from_slice(row.0.as_flattened());
    }
    match k::g3_animation_report(
        m.record.as_ref()?.bytes(),
        &m.spans,
        part as u32,
        &p.scratch.report,
        world.0.as_flattened(),
        &camera,
        &mut bounds,
    )
    .unwrap()
    {
        0 => Some(Some(Placed::new(
            bounds[..4].try_into().unwrap(),
            bounds[4],
        ))),
        1 => Some(None),
        _ => None,
    }
}
