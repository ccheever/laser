// Build with the actual adapter conversion routine, without constructing
// a multi-gigabyte string. A bad retry must never request another buffer.
#[test]
fn refusal() {
    assert_eq!(convert(|_| -1), None);
}

#[test]
fn oversized_retry() {
    for response in [-2 - (i64::from(u32::MAX) + 1), i64::MIN] {
        let mut calls = 0;
        let result = convert(|_| {
            calls += 1;
            assert_eq!(calls, 1);
            response
        });
        assert_eq!(result, None);
        assert_eq!(calls, 1);
    }
}

#[test]
fn exact_retry() {
    let mut lengths = Vec::new();
    let result = convert(|bytes| {
        lengths.push(bytes.len());
        if bytes.len() < 65 {
            return -67;
        }
        bytes.fill(b'x');
        65
    });
    assert_eq!(lengths, [64, 65]);
    assert_eq!(result, Some("x".repeat(65)));
}
