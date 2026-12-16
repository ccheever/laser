#[test]
fn ah_large_frames() {
    let headers = vec![("A".into(), "xy".repeat(33_000))];
    let encoded = encode_http_headers(&headers).unwrap();
    assert_eq!(encoded.len(), 66_013);
    assert_eq!(&encoded[13..], headers[0].1.as_bytes());
    let req = PendingHttp {
        id: u64::MAX,
        method: "POST".into(),
        url: "/".into(),
        headers,
        body: vec![0xab; 4097],
    };
    let packet = encode_http_requests(&[req]).unwrap();
    assert_eq!(&packet[4..12], &u64::MAX.to_le_bytes());
    assert_eq!(&packet[packet.len() - 4097..], &[0xab; 4097]);
}
