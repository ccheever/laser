use crate::ah_k as k;
use crate::ah_marshal::{pairs, requests};

pub(crate) struct QueueTransport {
    state: Vec<u64>,
    loans: BTreeMap<u64, Exchange>,
    packets: [u32; 2],
    meta: Vec<u64>,
    data: Vec<u8>,
    cancel: [u32; 1],
    ids: Vec<u64>,
}
impl QueueTransport {
    pub(crate) fn new() -> Self {
        let mut packets = [0; 2];
        let mut cancel = [0];
        assert!(k::ah_packet_reset(&mut packets).unwrap());
        assert!(k::ah_cancel_init(&mut cancel).unwrap());
        Self {
            state: vec![0; 2],
            loans: BTreeMap::new(),
            packets,
            meta: vec![],
            data: vec![],
            cancel,
            ids: vec![],
        }
    }
    fn packet(&self, id: u64) -> PendingHttp {
        let mut span = [0; 4];
        assert!(k::ah_packet_read(
            &self.packets,
            &self.meta,
            self.data.len().try_into().unwrap(),
            id,
            &mut span
        )
        .unwrap());
        let [first, after, start, end] = span.map(|n| n as usize);
        let mut lengths = self.meta[first..after].iter().copied();
        let mut data = &self.data[start..end];
        let mut string = |n: u64| {
            let (s, tail) = data.split_at(n as usize);
            data = tail;
            String::from_utf8(s.to_vec()).unwrap()
        };
        let method = string(lengths.next().unwrap());
        let url = string(lengths.next().unwrap());
        let headers = (0..lengths.next().unwrap())
            .map(|_| {
                (
                    string(lengths.next().unwrap()),
                    string(lengths.next().unwrap()),
                )
            })
            .collect();
        assert_eq!(lengths.next(), Some(data.len() as u64));
        PendingHttp {
            id,
            method,
            url,
            headers,
            body: data.to_vec(),
        }
    }
    pub(crate) fn take(&mut self) -> Vec<PendingHttp> {
        let mut ids = vec![
            0;
            k::ah_exchange_pending(&self.state)
                .unwrap()
                .try_into()
                .unwrap()
        ];
        let n = k::ah_http_dispatch(&mut self.state, &mut ids).unwrap();
        assert_eq!(n, ids.len() as i64);
        let requests = ids.into_iter().map(|id| self.packet(id)).collect();
        assert!(k::ah_packet_reset(&mut self.packets).unwrap());
        requests
    }
    pub(crate) fn cancelled(&mut self) -> Vec<u64> {
        let mut out = vec![0; self.ids.len()];
        let n = k::ah_cancel_take(&mut self.cancel, &self.ids, &mut out).unwrap();
        out.truncate(n.try_into().unwrap());
        out
    }
    pub(crate) fn retire(&mut self, value: u64, abort: bool) -> Option<Exchange> {
        let mut out = [0; 2];
        if k::ah_http_retire(&mut self.state, value, abort, &mut out).unwrap() == 0 {
            return None;
        }
        let [id, publish] = out;
        if abort && publish == 0 {
            assert!(
                k::ah_packet_retire(&mut self.packets, &mut self.meta, &mut self.data, id).unwrap()
            );
        }
        loop {
            let need =
                k::ah_cancel_enqueue(&mut self.cancel, &mut self.ids, id, publish != 0).unwrap();
            if need == 0 {
                break;
            }
            assert_ne!(need, u64::MAX);
            self.ids.resize(need.try_into().unwrap(), 0);
        }
        self.loans.remove(&id)
    }
}
impl Transport for QueueTransport {
    fn start(&mut self, exchange: Exchange, request: &Request) {
        let size = k::ah_exchange_size(self.state[1]).unwrap();
        assert_ne!(size, u64::MAX);
        self.state.resize(size.try_into().unwrap(), 0);
        let id = k::ah_http_start(&mut self.state, exchange.info().ticket).unwrap();
        assert_ne!(id, 0);
        self.loans.insert(id, exchange);
        let (headers, bytes) = pairs(&request.headers);
        let mut lengths = vec![request.method.len() as u64, request.url.len() as u64];
        lengths.extend(headers);
        lengths.push(request.body.len() as u64);
        let data = [
            request.method.as_bytes(),
            request.url.as_bytes(),
            &bytes,
            &request.body,
        ]
        .concat();
        loop {
            let need = k::ah_packet_start(
                &mut self.packets,
                &mut self.meta,
                &mut self.data,
                id,
                &lengths,
                &data,
            )
            .unwrap();
            if need == 0 {
                break;
            }
            assert_ne!(need, u64::MAX);
            self.meta.resize((need >> 32) as usize, 0);
            self.data.resize(need as u32 as usize, 0);
        }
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
