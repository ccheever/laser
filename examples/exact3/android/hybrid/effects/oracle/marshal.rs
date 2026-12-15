use crate::http::PendingHttp;

fn append(headers: &[(String, String)], meta: &mut Vec<u64>, data: &mut Vec<u8>) {
    meta.push(headers.len() as u64);
    for (name, value) in headers {
        for s in [name, value] {
            meta.push(s.len() as u64);
            data.extend(s.as_bytes());
        }
    }
}

pub fn pairs(headers: &[(String, String)]) -> (Vec<u64>, Vec<u8>) {
    let (mut meta, mut data) = (Vec::new(), Vec::new());
    append(headers, &mut meta, &mut data);
    (meta, data)
}

pub fn requests(req: &[PendingHttp]) -> (Vec<u64>, Vec<u8>) {
    let (mut meta, mut data) = (vec![req.len() as u64], Vec::new());
    for r in req {
        meta.extend([r.id, r.method.len() as u64, r.url.len() as u64]);
        data.extend(r.method.as_bytes());
        data.extend(r.url.as_bytes());
        append(&r.headers, &mut meta, &mut data);
        meta.push(r.body.len() as u64);
        data.extend(&r.body);
    }
    (meta, data)
}
