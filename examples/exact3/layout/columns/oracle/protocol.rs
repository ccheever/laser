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
