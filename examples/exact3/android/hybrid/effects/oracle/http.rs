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

impl QueueTransport {
    pub(crate) fn snapshot_ids(&self, value: u64) -> Vec<u8> {
        let mut state = vec![value, self.next_id - 1, self.exchanges.len() as u64];
        for (id, ex) in &self.exchanges {
            state.extend([
                *id,
                ex.info().ticket,
                self.started.iter().any(|r| r.id == *id) as u64,
            ]);
        }
        crate::ah_trace::words(&state)
    }
    pub(crate) fn trace_take(&mut self) -> Vec<PendingHttp> {
        let x = self.snapshot_ids(0);
        let out = std::mem::take(&mut self.started);
        let ids = out.iter().map(|r: &PendingHttp| r.id).collect::<Vec<_>>();
        let mut answer = self.snapshot_ids(ids.len() as u64);
        answer.extend(crate::ah_trace::words(&ids));
        crate::ah_trace::emit(21, &x, &answer);
        out
    }
    pub(crate) fn trace_remove(&mut self, id: u64) -> Option<Exchange> {
        let x = self.snapshot_ids(id);
        let out = self.exchanges.remove(&id);
        crate::ah_trace::emit(22, &x, &self.snapshot_ids(out.is_some() as u64));
        out
    }
}

pub fn launch_requests(b: &[u8], url: &str) -> Vec<PendingHttp> {
    let out = rust_launch_requests(b, url);
    for (i, r) in exact_loader::launch::requests(b, url)
        .into_iter()
        .enumerate()
    {
        let mut x = (i as u32).to_le_bytes().to_vec();
        x.extend(r.method.as_bytes());
        let found = out.iter().find(|p| p.id == i as u64 + 1);
        crate::ah_trace::emit(24, &x, &found.map_or(0, |p| p.id).to_le_bytes());
    }
    out
}
pub fn launch_urls(b: &[u8], url: &str) -> Vec<String> {
    let out = rust_launch_urls(b, url);
    if let Ok(plan) = Plan::decode(b) {
        let mut previous = Vec::new();
        let mut ends = Vec::new();
        for row in &LaunchSet::derive(&plan).rows {
            let Some(r) = exact_loader::launch::resolve(&plan, row, url) else {
                continue;
            };
            let mut x = crate::ah_trace::words(&[
                r.method.len() as u64,
                r.url.len() as u64,
                r.body.len() as u64,
                ends.len() as u64,
                previous.len() as u64,
            ]);
            x.extend(r.method.as_bytes());
            x.extend(r.url.as_bytes());
            x.extend(&previous);
            x.extend(crate::ah_trace::words(&ends));
            x.extend(packed(crate::ah_marshal::pairs(&r.headers)));
            let included = r.body.is_empty()
                && rust_preload_stands_in(&r.method, &r.headers)
                && !out[..ends.len()].contains(&r.url);
            crate::ah_trace::emit(25, &x, &[included as u8]);
            if included {
                assert_eq!(out[ends.len()], r.url);
                previous.extend(r.url.as_bytes());
                ends.push(previous.len() as u64);
            }
        }
        assert_eq!(ends.len(), out.len());
    }
    out
}

fn observe_frame(request: &Request, row: &PendingHttp) {
    let (meta, h) = crate::ah_marshal::pairs(&request.headers);
    let mut x = crate::ah_trace::words(&[
        request.method.len() as u64,
        request.url.len() as u64,
        h.len() as u64,
    ]);
    x.extend(crate::ah_trace::words(&meta));
    x.extend(request.method.as_bytes());
    x.extend(request.url.as_bytes());
    x.extend(h);
    x.extend(&request.body);
    let mut bytes = vec![];
    let mut spans = vec![];
    let mut push = |data: &[u8]| {
        spans.extend([bytes.len() as u32, data.len() as u32]);
        bytes.extend_from_slice(data);
    };
    push(row.method.as_bytes());
    push(row.url.as_bytes());
    for (name, value) in &row.headers {
        push(name.as_bytes());
        push(value.as_bytes());
    }
    push(&row.body);
    let body = spans.split_off(spans.len() - 2);
    spans.splice(
        4..4,
        [
            spans[2] + spans[3],
            row.headers.len() as u32,
            body[0],
            body[1],
        ],
    );
    let mut expected: Vec<u8> = spans.into_iter().flat_map(u32::to_le_bytes).collect();
    expected.extend(bytes);
    crate::ah_trace::emit(26, &x, &expected);
}
