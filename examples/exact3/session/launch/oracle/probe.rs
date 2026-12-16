// A failed assertion is mandatory when any generated entry returns early.
include!("probe_bindings.rs");

fn main() {
    let mut text = [0; 128];
    assert_eq!(ses_launch_extend(0, b"\x01").unwrap(), 0x100000001b3);
    assert_eq!(ses_launch_finish_id(8).unwrap(), 5);
    assert_eq!(ses_launch_mint(0, 1, false, 2, 3).unwrap() & 1, 1);
    assert_eq!(ses_launch_extension(1, 2, &mut text).unwrap(), 3);
    assert!(ses_launch_piece(1, 2, b"a", &mut text[..1]).unwrap());
    let left = SesLaunchEnd {
        unsaved: 1,
        ..Default::default()
    };
    assert_eq!(
        ses_after_close(true, true, true, &left, b"", &mut text)
            .unwrap()
            .tag,
        3
    );
    assert_eq!(ses_launch_digest(0, b"").unwrap(), 0xcbf29ce484222325);
    assert_eq!(ses_launch_identity(b"").unwrap(), 0x65f94e7242111193);
    assert_eq!(
        ses_launch_session_identity(b"", b"").unwrap(),
        0x65f94e7242111193
    );
    assert_eq!(ses_start_app_verifying(9, 2, 1, 0).unwrap().request.op, 1);
    assert_eq!(ses_start_app(9, 2, 1, 0).unwrap().request.op, 1);
    assert_eq!(ses_start_chosen(9, 2, 1, 2, 0, 0, 1).unwrap().request.op, 4);
    let mut f = ses_start_app_with_data(9, 2, 1, 1, 1).unwrap();
    assert_eq!(f.request.op, 3);
    let mut case = ses_start_chosen(3, 1, 1, 2, 1, 0, 0).unwrap();
    let mut saved = SesAppPlan::default();
    assert_eq!(ses_launch_suite(&mut case, &mut saved).unwrap(), 1);
    assert!(ses_app_calls(1).unwrap());
    let b = SesBegun {
        app: 1,
        ..Default::default()
    };
    let p = SesAppPlan {
        tag: 1,
        plan: 2,
        source_map: 0,
    };
    assert_eq!(ses_start_process(9, 3, &b, p, 0).unwrap().request.op, 22);
    let status = ses_launch_compile_status(b"lower-collection-port").unwrap();
    assert_eq!(status, 2);
    let c = SesCompletion {
        session: 9,
        epoch: 2,
        serial: 1,
        status,
        ..Default::default()
    };
    assert!(ses_launch_resume(&mut f, &c).unwrap());
    assert_eq!(f.request.op, 5);
    assert_eq!(ses_launch_line(1, 2, true, true).unwrap().action, 2);
    assert_eq!(ses_launch_flush(true).unwrap(), 250);
    assert!(ses_launch_shutdown(true).unwrap());
    assert!(ses_launch_end(0, 0, true).unwrap());
    assert_eq!(ses_close(1, false, true).unwrap(), 4);
    assert_eq!(ses_launch_copy(false, b".exact").unwrap(), 2);
    assert_eq!(ses_launch_claim(5, true, false, 0, 0).unwrap(), 6);
    assert_eq!(ses_start_for(3, true, false, true).unwrap(), 11);
    let msg = SesMsg {
        tag: 2,
        ..Default::default()
    };
    assert_eq!(ses_serve(&msg, 31, false).unwrap(), 17);
    assert_eq!(ses_launch_wait(true, 86400001, true).unwrap(), 2);
    assert_eq!(ses_launch_probe(true, false, false, true).unwrap(), 2);
    assert_eq!(ses_launch_hold(false, true).unwrap(), 30000);
    assert!(ses_launch_release(false, true).unwrap());
    assert_eq!(
        ses_launch_ask(&SesAsked::default(), false, false, false, false).unwrap(),
        3
    );
    assert_eq!(ses_launch_drain(11, true).unwrap(), 12);
    assert!(ses_launch_resolved(1, b"unknown", &[], &[], &[], &mut text).unwrap() < -2);
    let mut rows = [SesLaunchSlot::default(); 2];
    let mut q = SesLaunchQueue::default();
    assert_eq!(ses_launch_park(&mut q, &mut rows, 2, 8).unwrap(), 1);
    assert_eq!(ses_launch_soonest(q, &rows).unwrap(), 1);
    assert_eq!(ses_launch_scan(&mut rows[0], false, false, 3).unwrap(), 1);
    let pick = ses_launch_poll(&mut q, &mut rows, 0, 0, false, 3).unwrap();
    assert_eq!((pick.slot, pick.action, pick.seq), (1, 1, 2));
    assert!(ses_launch_take(&mut q, &mut rows, 1).unwrap());
    let mut index = SesLaunchIndex::default();
    let mut leaves = [SesLaunchNode::default(); 1];
    assert_eq!(ses_launch_index(&mut index, &mut leaves, 0, 91).unwrap(), 1);
    let mut links = SesLaunchStreams::default();
    let mut pool = [SesLaunchStream::default(); 1];
    assert_eq!(ses_launch_stream(&mut links, &mut pool, 0, 0).unwrap(), 1);
    let mut walk = SesLaunchWalk {
        op: 1,
        ..Default::default()
    };
    assert!(ses_launch_walk(&mut walk, 0).unwrap());
    assert_eq!(walk.op, 2);
    let mut view = SesLaunchView::default();
    assert_eq!(
        ses_launch_view(&mut view, b"row_gap", false, 0, 0, 0, &mut text).unwrap(),
        1
    );
}
