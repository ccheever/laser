#[cfg(test)]
#[test]
fn loan_limits() {
    let max = i32::MAX.cast_unsigned();
    assert_eq!(count(max as usize).unwrap(), max);
    assert_eq!(extent(max - 1, 1).unwrap(), max);
    assert!(extent(max, 1).is_err());
    assert!(count(max as usize + 1).is_err());
    assert!(count(usize::MAX).is_err());
    assert!(extent(u32::MAX, 1).is_err());
    assert!(accepted(false).is_err());
}

#[test]
#[should_panic(expected = "expected the content's intrinsic sizes")]
fn missing_intrinsic() {
    protocol(k::lc_host_check(20, 0, true).unwrap());
}

#[test]
#[should_panic(expected = "unreachable code")]
fn wrong_layout() {
    protocol(k::lc_host_check(15, 1, true).unwrap());
}

#[test]
#[should_panic(expected = "column ordinal overflow")]
fn overflow() {
    protocol(904);
}

#[test]
fn startup_and_unpublished_root() {
    let mut session = Session::new(1).unwrap();
    session.create(0).unwrap();
    assert!(session.begin(0, 0).unwrap());
    assert_eq!(session.request(0, false).unwrap(), 0);
    assert_eq!(session.request(0, false).unwrap(), 0);
    assert_eq!(session.request(0, true).unwrap(), 2);
    assert_eq!(session.request(0, false).unwrap(), 1);
    assert!(session.style(0, &[0; 22]).unwrap());
    assert!(session.style(0, &[0; 22]).unwrap());
    assert!(session.init(0, &[0; 19]).unwrap());
    assert!(!session.init(0, &[0; 19]).unwrap());
    assert_eq!(session.request(0, false).unwrap(), 3);
    assert_eq!(session.request(0, false).unwrap(), 10);
    assert!(session.prior(0, 0, 10, 20).unwrap());
    assert!(session.trim(0, 0).unwrap());
    assert!(session.publish(0, 47).unwrap());
    assert_eq!(session.cancel(0, 0).unwrap(), 47);
    assert_eq!(session.cancel(0, 1).unwrap(), u32::MAX);
    let mut d = [0];
    assert!(session.retire(0, &mut d).unwrap());
    assert_eq!(d, [47]);
    assert_eq!(session.cancel(0, 0).unwrap(), u32::MAX);
}

fn row(auto_fill: bool, height: i32) -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(s.begin(0, 3).unwrap());
    assert_eq!(s.request(0, false).unwrap(), 3);
    for _ in 0..2 {
        assert!(s.style(0, &[0; 22]).unwrap());
    }
    let mut frame = [0; 19];
    frame[..4].copy_from_slice(&[50, 2, 100, 100]);
    frame[6] = 100;
    frame[9] = 100;
    frame[11] = 1;
    assert!(s.init(0, &frame).unwrap());
    let mut root = [0; 80];
    root[2] = 41;
    root[4] = 1;
    root[5] = 1;
    root[52] = i32::from(auto_fill);
    assert!(s.fragment(0, &root).unwrap());
    let mut child = [0; 80];
    child[0] = 1;
    child[2] = 42;
    child[9] = height;
    child[32] = 1;
    assert!(s.fragment(0, &child).unwrap());
    s
}

#[test]
fn retained_credit_and_record() {
    let mut s = row(true, 150);
    let mut bytes = [0u8; 28];
    bytes[0] = 1;
    bytes[4] = 100;
    assert!(s.prior(0, 0, 50, 100).unwrap());
    assert!(s.recorded(0, 0, 100, 1, 1, true, &bytes).unwrap());
    let mut v = [0; 24];
    assert_eq!(s.advance(0, &[0; 5], &mut v).unwrap(), 0);
    assert_eq!(v[11], 100);
    assert_eq!(s.advance(0, &[0; 5], &mut v).unwrap(), 0);
    assert_eq!(&v[2..5], &[0, 0, 1]);
    let mut col = [0; 4];
    assert_eq!(s.column(0, 0, &mut col).unwrap(), 28);
    let mut out = [0; 28];
    assert!(s.encode(0, 0, &mut out).unwrap());
    assert_eq!(out, bytes);
    assert_eq!(s.release(0, 0).unwrap(), u32::MAX);
    assert!(s.installed(0, 0, 42).unwrap());
    assert_eq!(s.cancel(0, 0).unwrap(), 41);
    assert_eq!(s.cancel(0, 1).unwrap(), 42);
    assert_eq!(s.cancel(0, 2).unwrap(), u32::MAX);
}

#[test]
fn first_and_continuing_pieces() {
    let mut s = row(true, 150);
    let mut v = [0; 24];
    assert_eq!(s.advance(0, &[0; 5], &mut v).unwrap(), 0);
    for i in 0..2 {
        assert_eq!(s.advance(0, &[0; 5], &mut v).unwrap(), 0);
        let mut p = [0; 20];
        assert_eq!(s.piece(0, i, &mut p).unwrap(), 1);
        assert_eq!(&p[15..20], &[1 - i.cast_signed(), 1, i.cast_signed(), 1, 1]);
        assert!(s.installed(0, i, 50 + i).unwrap());
        assert_eq!(s.release(0, i).unwrap(), 50 + i);
    }
    let mut col = [0; 4];
    assert_eq!(s.column(0, 1, &mut col).unwrap(), 0);
    let mut id = [0];
    for expected in [51, 50, 41] {
        assert!(!s.retire(0, &mut id).unwrap());
        assert_eq!(id, [expected]);
    }
    assert!(s.retire(0, &mut id).unwrap());
    assert_eq!(id, [u32::MAX]);
}

#[test]
fn trial_pieces_are_discarded() {
    let mut s = row(false, 150);
    let mut v = [0; 24];
    for phase in 0..=3 {
        assert_eq!(s.request(0, false).unwrap(), 10 + phase);
        assert_eq!(s.advance(0, &[0; 5], &mut v).unwrap(), 0);
        assert_eq!(v[23], i32::from(phase != 0));
    }
}

#[test]
fn rejected_prefix_stays_closed() {
    let mut fresh = row(true, 250);
    let mut v = [0; 24];
    assert_eq!(fresh.advance(0, &[0; 5], &mut v).unwrap(), 0);
    let mut s = row(true, 250);
    assert!(s.prior(0, 0, 50, 100).unwrap());
    for i in 0..2 {
        assert_eq!(fresh.advance(0, &[0; 5], &mut v).unwrap(), 0);
        let mut col = [0; 4];
        let len = fresh.column(0, i, &mut col).unwrap();
        let mut bytes = vec![0; usize::try_from(len).unwrap()];
        assert!(fresh.encode(0, i, &mut bytes).unwrap());
        // The first recorded search reached the end of the document.
        let reach = if i == 0 { i32::MAX } else { col[3] };
        assert!(s.recorded(0, col[2].cast_unsigned(), reach.cast_unsigned(), 1, 1, true, &bytes).unwrap());
    }
    assert_eq!(s.advance(0, &[0; 5], &mut v).unwrap(), 0);
    for _ in 0..2 {
        assert_eq!(s.advance(0, &[0; 5], &mut v).unwrap(), 0);
        assert_eq!(&v[2..5], &[1, 1, 0]);
    }
}

#[test]
fn absent_width_ignores_payload() {
    for (width, preferred, expected) in [(5000, false, [1280, 2560]), (0, false, [1280, 2560]), (5000, true, [640, 10000])] {
        let mut result = [0; 2];
        assert!(k::lc_intrinsic_finish(640, 1280, 0, 0, i32::MAX, 0, false, true, width, preferred, 2, 0, &mut result).unwrap());
        assert_eq!(result, expected);
    }
}
