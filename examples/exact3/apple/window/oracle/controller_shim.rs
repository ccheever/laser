// The two public signatures and the captured-session macro come from the
// pinned source. This helper only packs borrowed values and executes the
// single engine operation selected by the shared K session module.
unsafe fn apple_controller_host(
    extended: bool,
    raw: *mut c_void,
    owner: $crate::ContentOwnerId,
    sample: *const $crate::OwnerSample,
    left: f32,
    right: f32,
    keyboard: *const f32,
    regions: *const $crate::LayoutRegions,
) -> i32 {
    let flags = u32::from(extended) | (u32::from(cfg!(exact_apple_canvas)) << 1)
        | (u32::from(!sample.is_null()) << 2) | (u32::from(!keyboard.is_null()) << 3)
        | (u32::from(!regions.is_null()) << 4);
    let mut src = [0u32; 33];
    src[..4].copy_from_slice(&[owner.node, owner.generation, left.to_bits(), right.to_bits()]);
    #[cfg(not(exact_apple_canvas))]
    {
        if let Some(k) = keyboard.as_ref() { src[4] = k.to_bits(); }
        if let Some(v) = sample.as_ref() {
            let a = v.safe_area;
            src[5..12].copy_from_slice(&[v.width.to_bits(), v.height.to_bits(),
                a.top.to_bits(), a.right.to_bits(), a.bottom.to_bits(), a.left.to_bits(), v.cover]);
        }
        if let Some(r) = regions.as_ref() {
            src[12] = u32::from(r.present);
            for (word, value) in src[13..].iter_mut().zip(r.edges.iter().flatten()) {
                *word = value.to_bits();
            }
        }
    }
    let mut dst = [0u32; 34];
    let code = $crate::apple_control_update(flags, &src, &mut dst).unwrap();
    #[cfg(exact_apple_canvas)]
    { let _ = raw; code }
    #[cfg(not(exact_apple_canvas))]
    {
        if code != 1 { return code; }
        let session = &mut *raw.cast::<$session>();
        let owner = $crate::ContentOwnerId { node: dst[0], generation: dst[1] };
        let mut report = $crate::OwnerSample::default();
        report.width = f32::from_bits(dst[5]);
        report.height = f32::from_bits(dst[6]);
        report.safe_area.top = f32::from_bits(dst[7]);
        report.safe_area.right = f32::from_bits(dst[8]);
        report.safe_area.bottom = f32::from_bits(dst[9]);
        report.safe_area.left = f32::from_bits(dst[10]);
        report.cover = dst[11];
        let mut regions = $crate::LayoutRegions::default();
        regions.present = dst[12] != 0;
        for (value, word) in regions.edges.iter_mut().flatten().zip(&dst[13..33]) {
            *value = f32::from_bits(*word);
        }
        let result = session.engine().map(|loaded| loaded.engine.update_controller_regions(
            owner, report, (dst[33]!=0).then(|| f32::from_bits(dst[4])),
            [f32::from_bits(dst[2]), f32::from_bits(dst[3])], regions));
        session.record_resize_with_insets(result)
    }
}
