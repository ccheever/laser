fn packed((d, p): (Vec<u64>, Vec<u8>)) -> Vec<u8> {
    let mut x = (d.len() as u32).to_le_bytes().to_vec();
    x.extend(crate::ah_trace::words(&d));
    x.extend(p);
    x
}

pub fn decode_http_headers(b: &[u8]) -> Result<Vec<(String, String)>, String> {
    let result = rust_decode_http_headers(b);
    let mut out = vec![result.is_ok() as u8];
    match &result {
        Ok(v) => out.extend(packed(crate::ah_marshal::pairs(v))),
        Err(e) => out.extend(e.as_bytes()),
    }
    crate::ah_trace::emit(10, b, &out);
    result
}
pub fn encode_http_headers(h: &[(String, String)]) -> Result<Vec<u8>, String> {
    let result = rust_encode_http_headers(h)?;
    crate::ah_trace::emit(11, &packed(crate::ah_marshal::pairs(h)), &result);
    Ok(result)
}
pub fn encode_http_requests(r: &[PendingHttp]) -> Result<Vec<u8>, String> {
    let result = rust_encode_http_requests(r)?;
    crate::ah_trace::emit(12, &packed(crate::ah_marshal::requests(r)), &result);
    Ok(result)
}
pub fn preload_stands_in(method: &str, h: &[(String, String)]) -> bool {
    let result = rust_preload_stands_in(method, h);
    let mut x = (method.len() as u32).to_le_bytes().to_vec();
    x.extend(method.as_bytes());
    x.extend(packed(crate::ah_marshal::pairs(h)));
    crate::ah_trace::emit(13, &x, &[result as u8]);
    result
}
pub fn failure_kind_from_wire(kind: u32) -> FailureKind {
    let result = rust_failure_kind_from_wire(kind);
    let code = match result {
        FailureKind::Refused => 1,
        FailureKind::Timeout => 2,
        FailureKind::Network => 0,
        _ => unreachable!(),
    };
    crate::ah_trace::emit(14, &kind.to_le_bytes(), &[code]);
    result
}

#[test]
fn ah_frame_boundaries() {
    for k in [0, 1, 2, 3, u32::MAX] {
        failure_kind_from_wire(k);
    }
    for n in [0, 1, 2, 255, 256, 257] {
        let h = vec![(String::new(), String::new()); n];
        let b = encode_http_headers(&h).unwrap();
        let _ = decode_http_headers(&b);
    }
    let h = vec![("AcCePt".to_owned(), "application/json".to_owned())];
    let b = encode_http_headers(&h).unwrap();
    for i in 0..=b.len() {
        let _ = decode_http_headers(&b[..i]);
    }
    for i in 0..b.len() {
        let mut bad = b.clone();
        bad[i] = 255;
        let _ = decode_http_headers(&bad);
    }
    let mut bad = b;
    bad.push(0);
    let _ = decode_http_headers(&bad);
    let _ = decode_http_headers(&[255; 4]);
    for method in ["", "gET", "GET", "POST", "get "] {
        for headers in [
            vec![],
            h.clone(),
            [h.clone(), h.clone()].concat(),
            vec![("accept".into(), "application/JSON".into())],
            vec![("accept".into(), "".into())],
            vec![("x".into(), "application/json".into())],
            vec![
                ("accept".into(), "application/json".into()),
                ("except".into(), "application/json".into()),
            ],
        ] {
            preload_stands_in(method, &headers);
        }
    }
}
