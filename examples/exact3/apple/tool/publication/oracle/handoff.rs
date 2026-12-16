// Exercise the lead join as a consumer. Provider completions here are
// synthetic. No live compiler, code signer or host lock is involved.
include!("abi/apple_join.rs");

#[test]
fn new_build_enters_stamp_and_cancels_after_claim() {
    assert_eq!(at_resident_launch(5, true, false).unwrap(), 6);
    let mut j = [0; 14];
    let mut step = at_prebuilt_stamp(&mut j, 1, 0, 0, 0, 0, false).unwrap();
    for expected in [1, 2, 3, 4, 6, 7, 8] {
        assert_eq!(step, expected);
        let seq = j[1];
        step = at_prebuilt_stamp(&mut j, 1, seq, step, 0, 0, step == 8).unwrap();
    }
    assert_eq!(step, 41);
    assert_eq!((j[5], j[11]), (1, 1));
    let seq = j[1];
    assert_eq!(
        at_prebuilt_stamp(&mut j, 1, seq, 41, 0, 0, false).unwrap(),
        42
    );
    assert_eq!((j[3], j[8], j[11]), (0, u32::MAX as u64, 0));
    assert_eq!(
        at_prebuilt_stamp(&mut j, 1, seq, 41, 0, 0, false).unwrap(),
        43
    );
}

#[test]
fn replacement_checks_a_previous_declaration_before_a_claim() {
    let mut req = [0; 7];
    assert!(at_publication_replace_in(9, 2, 3, 4, 5, 6, u32::MAX, 8, &mut req).unwrap());
    assert_eq!(req, [u32::MAX, 4, 5, 6, 3, 9, 8]);
    let mut j = [0; 14];
    let previous = if req[5] == u32::MAX { 0 } else { 2 };
    assert_eq!(
        at_prebuilt_stamp(&mut j, 7, 0, 0, 0, previous, false).unwrap(),
        1
    );
    assert_eq!(at_prebuilt_stamp(&mut j, 7, 1, 1, 0, 0, false).unwrap(), 3);
    assert_eq!(at_prebuilt_stamp(&mut j, 7, 2, 3, 0, 0, false).unwrap(), 42);
    assert_eq!((j[4], j[8], j[11]), (1, u32::MAX as u64, 0));
}

#[test]
fn product_check_requests_sharing_separately_from_resident_inspection() {
    let mut bytes = [0; 16];
    for (canvas, world) in [(false, false), (false, true), (true, false), (true, true)] {
        let request = at_product_refusals(&[], canvas, world, &mut bytes).unwrap();
        assert_eq!(request, -(7 * 256 + i64::from(canvas || world)));
        assert_eq!(bytes, [0; 16]);
    }
}
