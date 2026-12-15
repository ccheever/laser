use crate::ah_k as k;
use crate::ah_marshal::{pairs, requests};

pub(crate) struct QueueTransport {
    state: Vec<u64>,
    loans: BTreeMap<u64, Exchange>,
    pending: BTreeMap<u64, PendingHttp>,
    pub(crate) aborted: Vec<u64>,
}
impl QueueTransport {
    pub(crate) fn new() -> Self {
        Self {
            state: vec![0; 2],
            loans: BTreeMap::new(),
            pending: BTreeMap::new(),
            aborted: Vec::new(),
        }
    }
    pub(crate) fn take(&mut self) -> Vec<PendingHttp> {
        let mut ids = vec![0; self.pending.len()];
        let n = k::ah_http_dispatch(&mut self.state, &mut ids).unwrap();
        ids[..usize::try_from(n).unwrap()]
            .iter()
            .map(|id| self.pending.remove(id).unwrap())
            .collect()
    }
    pub(crate) fn retire(&mut self, value: u64, abort: bool) -> Option<Exchange> {
        let mut out = [0; 2];
        if k::ah_http_retire(&mut self.state, value, abort, &mut out).unwrap() == 0 {
            return None;
        }
        let [id, publish] = out;
        if abort {
            self.pending.remove(&id);
        }
        if publish != 0 {
            self.aborted.push(id);
        }
        self.loans.remove(&id)
    }
}
impl Transport for QueueTransport {
    fn start(&mut self, exchange: Exchange, request: &Request) {
        self.state.resize(5 + 3 * self.state[1] as usize, 0);
        let id = k::ah_http_start(&mut self.state, exchange.info().ticket).unwrap();
        assert_ne!(id, 0);
        self.loans.insert(id, exchange);
        self.pending.insert(
            id,
            PendingHttp {
                id,
                method: request.method.clone(),
                url: request.url.clone(),
                headers: request.headers.clone(),
                body: request.body.clone(),
            },
        );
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
    exact_loader::launch::requests(b, url)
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
    let Ok(plan) = Plan::decode(b) else {
        return Vec::new();
    };
    let (mut previous, mut ends, mut out) = (Vec::new(), Vec::new(), Vec::new());
    for row in &LaunchSet::derive(&plan).rows {
        if let Some(r) = exact_loader::launch::resolve(&plan, row, url) {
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
    }
    out
}
