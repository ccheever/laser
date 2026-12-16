// Installed only for the extra controls, after the unchanged suites.
#[test]
fn gm_binding_round_trip() {
    use crate::pacing_tests::{PacingSeed, SURFACE, attached};

    let mut device = attached(PacingSeed::LinkAbsent);
    let s = device.layers.get_mut(&SURFACE).unwrap();
    assert!(s.executor_pending.get().is_none());
    let slot = s.executor_slot();
    let live = Arc::new(AtomicBool::new(true));
    let update = pacing::DisplayUpdate {
        serial: 0,
        arrived: f64::from_bits(0x7ff8_0000_0000_1234),
        target: -0.0,
        target_presentation: f64::from_bits(1),
        drawable_id: usize::MAX,
    };
    let tick = || pacing::Pending { drawable: None, update };
    let (mut direct, shown) = pacing::PendingLoan::for_frame(tick());
    assert!(direct.is_some(), "direct handoff must retain its row");
    assert_eq!(shown.arrived.to_bits(), update.arrived.to_bits());
    assert_eq!(direct.take().unwrap().update.target.to_bits(), update.target.to_bits());
    assert!(direct.is_none());
    let bind = |pending| MetalFrameBinding {
        pending: Some(hold_update(&slot, pending)),
        live: live.clone(),
    };

    // The layer is 32x32. A held tick without a drawable permits a new extent.
    assert!(!s.fits_pending([64, 64]));
    let binding = bind(tick());
    assert!(slot.lock().unwrap().is_some(), "handoff must publish the update");
    assert!(s.fits_pending([64, 64]), "an occupied tick can lack a drawable");
    let saved = s.take_held().unwrap();
    assert!(saved.drawable.is_none());
    assert_eq!(saved.update.serial, 0);
    assert_eq!(saved.update.arrived.to_bits(), update.arrived.to_bits());
    assert_eq!(saved.update.target.to_bits(), update.target.to_bits());
    assert_eq!(saved.update.target_presentation.to_bits(), 1);
    assert_eq!(saved.update.drawable_id, usize::MAX);
    assert!(s.take_held().is_none());
    drop(binding);

    // The same retain must come back through the resize route. A newer
    // callback supersedes it before the old frame tries a second return.
    let shared = pacing::Shared::seeded(PacingSeed::None);
    let drawable = s.layer.next_drawable().unwrap();
    let identity = &*drawable as *const _;
    shared.deliver(Some(ffi::SendDrawable(drawable)), update, shared.begin_update());
    let fresh = shared.slot().pending.take().unwrap();
    let serial = fresh.update.serial;
    live.store(true, Ordering::Release);
    let binding = bind(fresh);
    assert!(s.fits_pending([32, 32]));
    assert!(!s.fits_pending([64, 64]));
    shared.put_back(s.take_held().unwrap(), true);
    assert!(shared.slot().awaiting_resize);
    let returned = shared.slot().pending.take().unwrap();
    assert_eq!(returned.update.serial, serial);
    assert!(std::ptr::eq(&*returned.drawable.as_ref().unwrap().0, identity));
    shared.deliver(None, update, shared.begin_update());
    shared.put_back(returned, true);
    let newer = shared.slot().pending.take().unwrap();
    assert_ne!(newer.update.serial, serial);
    assert!(newer.drawable.is_none());
    drop(binding);

    live.store(true, Ordering::Release);
    let binding = bind(tick());
    s.submitted();
    assert!(slot.lock().unwrap().is_none(), "submission must consume the update");
    drop(binding);
    live.store(true, Ordering::Release);
    drop(bind(tick()));
    assert!(slot.lock().unwrap().is_none(), "unused binding must return the update");
    assert!(!live.load(Ordering::Acquire));
}
