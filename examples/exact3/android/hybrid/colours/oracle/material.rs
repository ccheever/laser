fn trace_paint(
    mat: &Material,
    dark: bool,
    bg: u32,
    widths: [f32; 4],
    borders: [u32; 4],
) -> Vec<u32> {
    let mut row = vec![
        mat.material,
        mat.button_style,
        mat.tinted,
        mat.tint_light,
        mat.tint_dark,
        dark as u32,
        bg,
    ];
    row.extend(widths.map(f32::to_bits));
    row.extend(borders);
    row
}
pub(crate) fn apply_material_fallback(
    mat: &Material,
    dark: bool,
    bg: &mut u32,
    top: &mut f32,
    right: &mut f32,
    bottom: &mut f32,
    left: &mut f32,
    bt: &mut u32,
    br: &mut u32,
    bb: &mut u32,
    bl: &mut u32,
) {
    let before = trace_paint(
        mat,
        dark,
        *bg,
        [*top, *right, *bottom, *left],
        [*bt, *br, *bb, *bl],
    );
    rust_fallback(mat, dark, bg, top, right, bottom, left, bt, br, bb, bl);
    let after = trace_paint(
        mat,
        dark,
        *bg,
        [*top, *right, *bottom, *left],
        [*bt, *br, *bb, *bl],
    );
    crate::dynamic_colours::record(2, &before, &after[6..]);
}
pub(crate) fn effective_dark(snap: &Snapshot, node: u32, host: bool, ignore: bool) -> bool {
    let result = rust_dark(snap, node, host, ignore);
    if capture() {
        let mut words = vec![host as u32, ignore as u32];
        words.extend(chain(snap, node));
        crate::dynamic_colours::record(3, &words, &[result as u32]);
    }
    result
}
#[test]
fn material_edges() {
    for index in 0..39 {
        for dark in [false, true] {
            let button = if index <= 13 { index } else { 0 };
            let mat = Material {
                material: if index <= 13 { 0 } else { index },
                button_style: button,
                ..Default::default()
            };
            let mut bg = 0x12345600;
            let mut a = 0.;
            let mut b = 0.;
            let mut c = -0.;
            let mut d = 0.;
            let mut t = 0;
            let mut r = 1;
            let mut bot = 2;
            let mut l = 3;
            apply_material_fallback(
                &mat, dark, &mut bg, &mut a, &mut b, &mut c, &mut d, &mut t, &mut r, &mut bot,
                &mut l,
            );
        }
    }
}
