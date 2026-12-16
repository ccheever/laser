use crate::ah_k as k;
use crate::ah_marshal::{pairs, requests};

#[derive(Default)]
struct Frame {
    spans: Vec<u32>,
    bytes: Vec<u8>,
}
impl Frame {
    fn materialize(self, id: u64) -> PendingHttp {
        let span = |i: usize| {
            let at = self.spans[i] as usize;
            &self.bytes[at..][..self.spans[i + 1] as usize]
        };
        let text = |i| String::from_utf8(span(i).to_vec()).unwrap();
        PendingHttp {
            id,
            method: text(0),
            url: text(2),
            body: span(6).to_vec(),
            headers: (0..self.spans[5] as usize)
                .map(|i| (text(8 + 4 * i), text(10 + 4 * i)))
                .collect(),
        }
    }
}

pub(crate) struct QueueTransport {
    state: Vec<u64>,
    loans: Vec<Exchange>,
    pending: Vec<Frame>,
    aborted: Vec<u64>,
}
impl QueueTransport {
    pub(crate) fn new() -> Self {
        Self {
            state: vec![0; 2],
            loans: Vec::new(),
            pending: Vec::new(),
            aborted: vec![0],
        }
    }
    pub(crate) fn take(&mut self) -> Vec<PendingHttp> {
        let mut ids = vec![0; self.pending.len()];
        let n = k::ah_http_dispatch(&mut self.state, &mut ids).unwrap();
        assert_eq!(n as usize, self.pending.len());
        self.pending
            .drain(..)
            .zip(ids)
            .map(|(frame, id)| frame.materialize(id))
            .collect()
    }
    pub(crate) fn take_aborts(&mut self) -> Vec<u64> {
        let mut ids = vec![0; self.aborted[0] as usize];
        let n = k::ah_http_take_aborts(&mut self.aborted, &mut ids).unwrap();
        assert_eq!(n as usize, ids.len());
        ids
    }
    pub(crate) fn retire(&mut self, value: u64, abort: bool) -> Option<Exchange> {
        let mut out = [0; 4];
        if abort {
            self.aborted.resize(self.aborted[0] as usize + 2, 0);
        }
        match k::ah_http_retire(&mut self.state, value, abort, &mut out, &mut self.aborted).unwrap()
        {
            0 => None,
            1 => {
                if out[3] != u64::MAX {
                    self.pending.remove(out[3] as usize);
                }
                Some(self.loans.remove(out[2] as usize))
            }
            _ => unreachable!(),
        }
    }
}
impl Transport for QueueTransport {
    fn start(&mut self, exchange: Exchange, request: &Request) {
        let (meta, h) = pairs(&request.headers);
        let mut frame = Frame {
            spans: vec![0; 8 + 2 * (meta.len() - 1)],
            bytes: vec![0; request.method.len() + request.url.len() + h.len() + request.body.len()],
        };
        assert_eq!(
            k::ah_http_store(
                request.method.as_bytes(),
                request.url.as_bytes(),
                &meta[1..],
                &h,
                &request.body,
                &mut frame.spans,
                &mut frame.bytes
            )
            .unwrap(),
            1
        );
        self.state.resize(5 + 3 * self.state[1] as usize, 0);
        let id = k::ah_http_start(&mut self.state, exchange.info().ticket).unwrap();
        assert_ne!(id, 0);
        self.loans.push(exchange);
        self.pending.push(frame);
    }
    fn abort(&mut self, exchange: &Exchange) {
        self.retire(exchange.info().ticket, true);
    }
}

fn framed((meta, data): (Vec<u64>, Vec<u8>), req: bool) -> Result<Vec<u8>, String> {
    let mut dst = vec![0; 8 * meta.len() + data.len()];
    let mut err = [0; 128];
    let n = if req {
        k::ah_http_encode_http_requests(&meta, &data, &mut dst, &mut err)
    } else {
        k::ah_http_encode_http_headers(&meta, &data, &mut dst, &mut err)
    }
    .unwrap();
    if n < 0 {
        return Err(String::from_utf8(err[..(-3 - n) as usize].to_vec()).unwrap());
    }
    dst.truncate(n as usize);
    Ok(dst)
}
pub fn encode_http_headers(h: &[(String, String)]) -> Result<Vec<u8>, String> {
    framed(pairs(h), false)
}
pub fn encode_http_requests(r: &[PendingHttp]) -> Result<Vec<u8>, String> {
    framed(requests(r), true)
}
pub fn decode_http_headers(data: &[u8]) -> Result<Vec<(String, String)>, String> {
    let mut spans = [0; 1024];
    let mut err = [0; 128];
    let n = k::ah_http_decode_http_headers(data, &mut spans, &mut err).unwrap();
    if n < 0 {
        return Err(String::from_utf8(err[..(-3 - n) as usize].to_vec()).unwrap());
    }
    let at =
        |s: &[u32]| String::from_utf8(data[s[0] as usize..][..s[1] as usize].to_vec()).unwrap();
    Ok(spans[..4 * n as usize]
        .chunks_exact(4)
        .map(|p| (at(p), at(&p[2..])))
        .collect())
}
pub fn failure_kind_from_wire(kind: u32) -> FailureKind {
    match k::ah_http_failure_kind_from_wire(kind).unwrap() {
        1 => FailureKind::Refused,
        2 => FailureKind::Timeout,
        _ => FailureKind::Network,
    }
}
pub fn preload_stands_in(method: &str, h: &[(String, String)]) -> bool {
    let (meta, data) = pairs(h);
    k::ah_http_preload_stands_in(method.as_bytes(), &meta[1..], &data).unwrap()
}
pub fn launch_requests(b: &[u8], url: &str) -> Vec<PendingHttp> {
    crate::ah_launch::requests(b, url)
        .into_iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let id =
                k::ah_http_launch_requests(r.method.as_bytes(), u32::try_from(i).unwrap()).unwrap();
            if id == 0 {
                return None;
            }
            Some(PendingHttp {
                id,
                method: r.method,
                url: r.url,
                headers: r.headers,
                body: r.body,
            })
        })
        .collect()
}
pub fn launch_urls(b: &[u8], url: &str) -> Vec<String> {
    let Some((_, rows)) = crate::ah_launch::collect(b, url, true) else {
        return Vec::new();
    };
    let (mut previous, mut ends, mut out) = (Vec::new(), Vec::new(), Vec::new());
    for r in rows {
        let (meta, data) = pairs(&r.headers);
        if k::ah_http_launch_urls(
            r.method.as_bytes(),
            &meta[1..],
            &data,
            r.body.len() as u64,
            r.url.as_bytes(),
            &previous,
            &ends,
        )
        .unwrap()
        {
            previous.extend_from_slice(r.url.as_bytes());
            ends.push(u32::try_from(previous.len()).unwrap());
            out.push(r.url);
        }
    }
    out
}
