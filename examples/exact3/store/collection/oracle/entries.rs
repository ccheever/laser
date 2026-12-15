// Supplement the original suites at the public ABI. These calls exercise
// adapters for functions usually invoked directly inside the K module.
use super::*;

#[test]
fn boundary_records() {
    let mut h = [0; 128];
    assert_eq!(ca_validate_schema(&[0, 0], true, &mut h).unwrap(), 0);
    let mut frame = [0; 50];
    frame[0] = 2;
    frame[8] = 1;
    frame[12] = 1;
    assert!(col_checkpoint_read(&frame, &mut h, &mut [0; 32]).unwrap());
    assert_eq!(&h[..6], &[1, 1, 0, 0, 0, 0]);
    assert_eq!(col_rank(u32::MAX).unwrap(), u64::from(u32::MAX) + 1);
    assert!(col_reloaded(0, 1).unwrap());
    assert_eq!(
        col_cover_read(&[1, 0, 0, 0, 0, 0, 0, 0, 3], &mut h).unwrap(),
        2
    );
    assert_eq!(h[0], 3);
    assert!(col_covers(b"p", b"a", b"b", b"p", b"b", true).unwrap());
    assert!(!col_covers(b"p", b"a", b"b", b"p", b"b", false).unwrap());
    assert!(col_shape_whole(&[0; 17], false).unwrap());
    assert!(col_primary_valid(0, 1, 1, true).unwrap());
    assert_eq!(col_paged_head(&1u64.to_be_bytes(), &mut h).unwrap(), 1);
    assert!(col_origin_confirm(&[0; 8], &[0; 8]).unwrap());
    assert!(!col_origin_confirm(&[0; 8], &[1; 8]).unwrap());
}
#[test]
fn boundary_changes() {
    let mut state = [0; 5];
    let mut job = [0; 11];
    job[10] = 2;
    assert_eq!(col_space_job(1, &job, &[], 0, 1).unwrap(), 2);
    assert!(col_space_take(&mut state, 8, 4096, false).unwrap());
    assert_eq!(col_space_finish(&mut state, 2).unwrap(), 1);
    assert_eq!(
        col_jobs_cover(&[0, 0], b"", 1, b"", b"a", true, 1).unwrap(),
        0
    );
    let key = [b"a".as_slice(), &3u64.to_be_bytes()].concat();
    assert_eq!(col_change_cut(&key).unwrap(), 1);
    assert_eq!(col_find_cut(&key, &[0; 9], 4, &mut state).unwrap(), 2);
    assert_eq!(col_credit(1, 1, 1, 1, 1, false, false).unwrap(), 3);
    assert!(col_nearer(b"a", b"b", b"c", true).unwrap());
    assert!(col_projection(2, true, 1, 2).unwrap());
    assert!(col_offer(b"a", b"a", b"b", true, true).unwrap());
    assert!(col_notice_end(true, 7, 7).unwrap());
    // The integrated walk now calls this helper inside K. Exercise
    // the exported binding directly for the early-return control.
    assert_eq!(col_notice_actions(false, true, true).unwrap(), 1);
    assert_eq!(col_notice_actions(true, false, true).unwrap(), 0);
    assert_eq!(col_notice_actions(false, false, true).unwrap(), 2);
    assert_eq!(col_notice_actions(false, false, false).unwrap(), 0);
    assert_eq!(col_ticket_filter(&mut [0; 12], &[], 0, 0).unwrap(), 0);
    assert_eq!(col_stamp(&[], &[], 1, b"k").unwrap(), 0);
}
#[test]
fn boundary_probe() {
    assert_eq!(col_probe_chunk(0, false).unwrap(), 1000);
    let mut state = [0; 3];
    assert!(col_probe_edit(&mut state, 0, 1).unwrap());
    assert_eq!(state, [1, 0, 0]);
    assert_eq!(col_probe_parse(0, b"apart").unwrap(), 1);
    assert_eq!(col_probe_id(1, 10, 2, 3000).unwrap(), 12 * 7919 % 3000);
    assert_eq!(col_probe_first(0, &[5, 6, 7], 6).unwrap(), 2);
}
#[test]
fn boundary_owners() {
    let mut spans = spans::host::Session::new(1).unwrap();
    spans.create(0).unwrap();
    assert!(spans.add(0, b"p", b"a", b"b").unwrap());
    assert!(spans.intersects(0, b"p", b"a", b"b").unwrap());
    assert!(!spans.intersects(0, b"p", b"b", b"c").unwrap());
    let mut writes = writes::host::Session::new(1).unwrap();
    writes.create(0).unwrap();
    assert!(writes.begin(0, true, 64).unwrap());
    assert_eq!(writes.write(0, b"k", b"v", false, true).unwrap(), 0);
    assert!(writes.forget(0, b"k").unwrap());
    assert_eq!(writes.count(0).unwrap(), 0);
}
