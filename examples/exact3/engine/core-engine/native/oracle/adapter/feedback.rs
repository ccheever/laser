fn gesture_spec(dataset: &str) -> Option<String> {
    let mut dst = vec![0; dataset.len()];
    let n = ce_native_abi::ce_native_gesture_spec(dataset.as_bytes(), &mut dst).unwrap();
    if n == u32::MAX {
        return None;
    }
    dst.truncate(n as usize);
    Some(String::from_utf8(dst).unwrap())
}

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
