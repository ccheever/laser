// Included in surface.rs only for this probe, on stock and joined builds.
#[test]
fn held_update_matches_its_own_extent() {
    let mut device = MetalDevice::new(Capabilities::default()).unwrap();
    let id = SurfaceId(1);
    let config = MetalSurfaceConfig {
        width: 8,
        height: 8,
        format: WINDOW_FORMAT,
        allows_next_drawable_timeout: true,
    };
    device.attach_metal_layer(id, CAMetalLayer::new(), config).unwrap();
    let surface = device.metal_surface(id).unwrap();
    assert!(surface.fits_pending([8, 8]));
    assert!(!surface.fits_pending([9, 8]));
    let drawable = surface.layer.next_drawable().expect("8x8 drawable");
    let update = pacing::DisplayUpdate {
        serial: 1,
        arrived: 0.,
        target: 1.,
        target_presentation: 2.,
        drawable_id: 1,
    };
    let slot = surface.executor_slot();
    let mut pending = pacing::Pending { drawable: None, update };
    *slot.lock().unwrap() = Some(pending);
    assert!(surface.fits_pending([9, 8]));
    pending = slot.lock().unwrap().take().unwrap();
    pending.drawable = Some(ffi::SendDrawable(drawable));
    *slot.lock().unwrap() = Some(pending);
    assert!(surface.fits_pending([8, 8]));
    assert!(!surface.fits_pending([9, 8]), "held width differs");
    assert!(!surface.fits_pending([8, 9]), "held height differs");
    assert!(!surface.fits_pending([0, 8]));
    assert!(!surface.fits_pending([8, 0]));
    drop(slot.lock().unwrap().take());
    assert!(surface.fits_pending([8, 8]));
}
