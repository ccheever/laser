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

use crate::ah_effect_loans::Loans;

#[derive(Default)]
struct Packets {
    state: [u32; 2],
    meta: Vec<u64>,
    data: Vec<u8>,
}
impl Packets {
    fn start(&mut self, id: u64, request: &Request) {
        let (headers, h) = pairs(&request.headers);
        let mut lengths = vec![request.method.len() as u64, request.url.len() as u64];
        lengths.extend(headers);
        lengths.push(request.body.len() as u64);
        let src = [
            request.method.as_bytes(),
            request.url.as_bytes(),
            &h,
            &request.body,
        ]
        .concat();
        loop {
            let need = k::ah_packet_start(
                &mut self.state,
                &mut self.meta,
                &mut self.data,
                id,
                &lengths,
                &src,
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
    fn retire(&mut self, id: u64) {
        assert!(k::ah_packet_retire(&mut self.state, &mut self.meta, &mut self.data, id).unwrap());
    }
    fn take(&mut self, id: u64) -> PendingHttp {
        let mut range = [0; 4];
        assert!(k::ah_packet_read(
            &self.state,
            &self.meta,
            self.data.len().try_into().unwrap(),
            id,
            &mut range
        )
        .unwrap());
        let lengths = &self.meta[range[0] as usize..range[1] as usize];
        let src = &self.data[range[2] as usize..range[3] as usize];
        let mut frame = Frame {
            spans: vec![0; lengths.len() * 2],
            bytes: vec![0; src.len()],
        };
        assert_eq!(
            k::ah_http_unpack(lengths, src, &mut frame.spans, &mut frame.bytes).unwrap(),
            1
        );
        self.retire(id);
        frame.materialize(id)
    }
}

pub(crate) struct QueueTransport {
    state: Vec<u64>,
    loans: Loans<Exchange>,
    pending: Packets,
    aborted: Vec<u64>,
}
impl QueueTransport {
    pub(crate) fn new() -> Self {
        Self {
            state: vec![0; 2],
            loans: Loans::default(),
            pending: Packets::default(),
            aborted: vec![0],
        }
    }
    pub(crate) fn take(&mut self) -> Vec<PendingHttp> {
        let count = k::ah_exchange_pending(&self.state).unwrap();
        assert_ne!(count, u64::MAX);
        let mut ids = vec![0; count as usize];
        let n = k::ah_http_dispatch(&mut self.state, &mut ids).unwrap();
        assert_eq!(n as usize, ids.len());
        ids.into_iter().map(|id| self.pending.take(id)).collect()
    }
    pub(crate) fn take_aborts(&mut self) -> Vec<u64> {
        let mut ids = vec![0; self.aborted[0] as usize];
        let n = k::ah_http_take_aborts(&mut self.aborted, &mut ids).unwrap();
        assert_eq!(n as usize, ids.len());
        ids
    }
    pub(crate) fn retire(&mut self, value: u64, abort: bool) -> Option<Exchange> {
        let mut out = [0; 5];
        loop {
            match k::ah_http_retire(&mut self.state, value, abort, &mut out, &mut self.aborted)
                .unwrap()
            {
                0 => return None,
                -1 => {
                    assert!(out[0] > self.aborted.len() as u64);
                    self.aborted.resize(out[0] as usize, 0);
                }
                1 => {
                    for _ in 0..out[4] {
                        self.pending.retire(out[0]);
                    }
                    return Some(self.loans.remove(out[0]).expect("live exchange"));
                }
                _ => unreachable!(),
            }
        }
    }
}
impl Transport for QueueTransport {
    fn start(&mut self, exchange: Exchange, request: &Request) {
        let (id, replace) = assign(&mut self.state, exchange.info().ticket);
        if replace {
            self.loans.remove(id).expect("replaced exchange");
        }
        self.pending.start(id, request);
        self.loans.insert(id, exchange);
    }
    fn abort(&mut self, exchange: &Exchange) {
        self.retire(exchange.info().ticket, true);
    }
}

fn framed((meta, data): (Vec<u64>, Vec<u8>), req: bool) -> Result<Vec<u8>, String> {
    let capacity = meta.len().saturating_mul(8).saturating_add(data.len());
    if capacity > 65536 {
        return pieces(&meta, &data, req);
    }
    let mut dst = vec![0; capacity];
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
    let mut directory = [0; 3];
    let mut bank = Vec::new();
    let mut ends = vec![0; rows.len()];
    let mut result = Vec::new();
    for row in rows {
        let (meta, data) = pairs(&row.headers);
        loop {
            match k::ah_http_offer_url(
                row.method.as_bytes(),
                &meta[1..],
                &data,
                row.body.len() as u64,
                row.url.as_bytes(),
                &mut directory,
                &mut bank,
                &mut ends,
            )
            .unwrap()
            {
                -1 => bank.resize(directory[2] as usize, 0),
                0 => break,
                1 => {
                    result.push(row.url);
                    break;
                }
                _ => panic!("invalid URL storage"),
            }
        }
    }
    result
}
