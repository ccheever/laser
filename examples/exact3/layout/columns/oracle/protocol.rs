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
