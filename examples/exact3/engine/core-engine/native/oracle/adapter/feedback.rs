pub(super) fn press_feedback(
    sides: &mut Sides,
    node: u32,
    flags: u32,
    paint: Option<&exact_core_plan::paint::PaintInputs<'_>>,
) {
    let cue = ce_native_abi::ce_native_press_feedback(flags, paint.map_or(0, |p| p.press_haptic))
        .unwrap();
    if cue != 0 {
        side(sides, exact_scene::PressCue::new(node, cue));
    }
}
