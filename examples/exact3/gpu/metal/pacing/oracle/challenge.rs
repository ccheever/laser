pub fn challenge() {
    assert!(!validate_latency(1.0).is_ok(), "stock result: gm_pacing_latency");
    assert_eq!(frame_rate(Some(60.)).preferred,0., "stock result: gm_pacing_rate");
    let s = Shared::default();
    s.pause();
    assert!(!s.slot().paused, "stock result: gm_pacing_step");
    let s = Shared::default();
    s.begin_update();
    assert_eq!(s.slot().begun,2, "stock result: gm_link_begin");
    let s = Shared::default();
    s.deliver(None,DisplayUpdate{serial:0},0);
    assert_eq!(s.slot().delivered,0, "stock result: gm_link_deliver");
    let s = Shared::default();
    s.slot().orphan = Some(());
    let mut released = false;
    s.detached(Ok(()), |_| released=true);
    assert!(!released && s.slot().orphan.is_some(), "stock result: gm_link_detached");
    assert_eq!(choose_source(true,true),2, "stock result: gm_pacing_source");
    let state = Paced::Stopping(pacer(2),"failed");
    assert_eq!(state.pacing(),Pacing::NextDrawable("failed"), "stock result: gm_pacing_status");
    assert_eq!(pacer(2).orphan(()),Some(((),true)), "stock result: gm_pacing_claim");
    let p = pacer(0);
    p.shared.slot().fault=Some("bad".into());
    assert!(matches!(p.next(Duration::ZERO),Ok(None)), "stock result: gm_pacing_take");
    assert!(pacer(1).detached().is_none(), "stock result: gm_pacing_join");
}
