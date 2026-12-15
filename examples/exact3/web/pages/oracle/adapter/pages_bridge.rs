pub(crate) use web_pages_k::ffi as k;

pub(crate) fn text(mut f: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut bytes = vec![0; 128];
    loop {
        let n = f(&mut bytes).unwrap();
        if n == -1 {
            bytes.resize(bytes.len().checked_mul(2).unwrap(), 0);
        } else {
            let len = usize::try_from(n).unwrap();
            assert!(len <= bytes.len());
            bytes.truncate(len);
            return String::from_utf8(bytes).unwrap();
        }
    }
}

pub(crate) fn pack<'a>(items: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = Vec::new();
    let mut ends = vec![0];
    for s in items {
        bytes.extend_from_slice(s.as_bytes());
        ends.push(bytes.len().try_into().unwrap());
    }
    (bytes, ends)
}

// Typed boundary of the unchanged exact-route K request/response protocol.
fn route(request: serde_json::Value) -> serde_json::Value {
    let input = serde_json::to_vec(&request).unwrap();
    let mut size = 1024;
    loop {
        let mut out = vec![0; size];
        let mut words = vec![0; size];
        let n = web_pages_k::route::ffi::route_run(&input, &mut out, &mut words).unwrap();
        if n > 0 {
            return serde_json::from_slice(&out[..n as usize]).unwrap();
        }
        size = size.checked_mul(2).unwrap();
    }
}

pub(crate) fn canonical(url: &str) -> String {
    let value = route(serde_json::json!({"op":"canonical","arg":url}));
    serde_json::from_value(value).unwrap()
}

pub(crate) fn path(table: &exact_route::Table, name: &str, value: &str) -> Result<String, String> {
    let v = route(serde_json::json!({"op":"path","table":table,"name":name,"arg":[value]}));
    if let Some(msg) = v.get("message") {
        return Err(msg.as_str().unwrap().to_owned());
    }
    Ok(serde_json::from_value(v).unwrap())
}

pub(crate) fn row(tag: u32, url: &str, file: &str, independent: bool) -> serde_json::Value {
    let json = text(|dst| k::web_pages_row(tag, url.as_bytes(), file.as_bytes(), independent, dst));
    serde_json::from_str(&json).unwrap()
}
