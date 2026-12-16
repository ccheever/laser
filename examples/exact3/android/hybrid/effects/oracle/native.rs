use crate::{
    ah_marshal::{pairs, requests},
    http::*,
    PendingHttp,
};
use std::hint::black_box;

mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

include!(concat!(env!("AH_ADAPTER"), "/pieces.rs"));

fn decode(data: &[u8]) -> Result<Vec<(String, String)>, String> {
    let mut spans = [0; 1024];
    let mut err = [0; 128];
    let n = k::ah_http_decode_http_headers(data, &mut spans, &mut err).unwrap();
    if n < 0 {
        assert!(n <= -3, "{data:?}: {n}");
        return Err(String::from_utf8(err[..(-3 - n) as usize].to_vec()).unwrap());
    }
    let at =
        |s: &[u32]| String::from_utf8(data[s[0] as usize..][..s[1] as usize].to_vec()).unwrap();
    Ok(spans[..4 * n as usize]
        .chunks_exact(4)
        .map(|p| (at(p), at(&p[2..])))
        .collect())
}

#[test]
fn ah_generated() {
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    if mode == "bench" {
        return bench();
    }
    let mut seed = 0x12400012u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut accepted = 0;
    let mut rejected = 0;
    let mut preload = 0;
    let mut encodings = 0;
    let mut frames = 0;
    let mut out = vec![0; 16384];
    let mut err = [0; 128];
    let hdr = [
        ("Accept", "application/json"),
        ("AcCePt", "application/json"),
        ("", ""),
        ("x", "\r\n\0"),
        ("表", "é🐢"),
        ("ACCEPT", "Application/json"),
    ];
    let mut headers = Vec::new();
    let mut buf: Vec<u8> = Vec::new();
    for i in 0..1_000_000 {
        headers.clear();
        let k0 = next();
        let count = match i % 10000 {
            0 => 255,
            1 => 256,
            2 => 257,
            _ => (k0 >> 29) as usize,
        };
        for _ in 0..count {
            let (a, b) = hdr[(next() >> 12) as usize % hdr.len()];
            headers.push((a.to_owned(), b.to_owned()));
        }
        let method = ["gEt", "GET", "GET ", "POST", "", "get"][(next() >> 12) as usize % 6];
        let (meta, data) = pairs(&headers);
        let ok = rust_preload_stands_in(method, &headers);
        assert_eq!(
            k::ah_http_preload_stands_in(method.as_bytes(), &meta[1..], &data).unwrap(),
            ok,
            "{i} {method:?} {headers:?}"
        );
        preload += usize::from(ok);
        let encoded = rust_encode_http_headers(&headers).unwrap();
        let size = k::ah_http_encode_http_headers(&meta, &data, &mut out, &mut err).unwrap();
        assert_eq!(&out[..size as usize], encoded, "{i} {headers:?}");
        assert_eq!(pieces(&meta, &data, false).unwrap(), encoded);
        encodings += 1;
        buf.clear();
        buf.extend(&encoded);
        let x = next() as usize;
        let pos = (x >> 8) % buf.len();
        match i % 16 {
            0 => buf.truncate(pos),
            1 => buf[pos] ^= 255,
            2 => buf.extend_from_slice(&next().to_le_bytes()),
            3 => buf[..4].copy_from_slice(&next().to_le_bytes()),
            4 if buf.len() > 8 => buf[4..8].copy_from_slice(&u32::MAX.to_le_bytes()),
            5 => buf.clear(),
            6 => buf.truncate(x % 4),
            7 => buf[pos] = ((i >> 4) & 255) as u8,
            8 => {
                buf.clear();
                buf.extend([1, 0, 0, 0, 1, 0, 0, 0, (i >> 4) as u8, 0, 0, 0, 0]);
            }
            9 => {
                buf.clear();
                for _ in 0..x % 35 {
                    buf.push((next() >> 16) as u8);
                }
            }
            _ => {}
        }
        let want = rust_decode_http_headers(&buf);
        assert_eq!(decode(&buf), want, "{i} {buf:?}");
        if want.is_ok() {
            accepted += 1
        } else {
            rejected += 1
        }
        let mut req = vec![PendingHttp {
            id: (u64::from(next()) << 32) | u64::from(next()),
            method: method.into(),
            url: format!("/é/{x}"),
            headers: std::mem::take(&mut headers),
            body: vec![(i >> 4) as u8; x % 32],
        }];
        if i % 7 == 0 {
            req.clear();
        }
        if i % 7 == 1 {
            req.push(req[0].clone());
        }
        let (meta, data) = requests(&req);
        let size = k::ah_http_encode_http_requests(&meta, &data, &mut out, &mut err).unwrap();
        assert_eq!(
            &out[..size as usize],
            rust_encode_http_requests(&req).unwrap(),
            "{i} {req:?}"
        );
        assert_eq!(pieces(&meta, &data, true).unwrap(), &out[..size as usize]);
        frames += 1;
        if let Some(first) = req.into_iter().next() {
            headers = first.headers;
        }
    }
    std::fs::write(std::env::var("AH_RESULTS").unwrap(),format!("headers {encodings}\nrequests {frames}\nheader_fragments {encodings}\nrequest_fragments {frames}\npreload {} {preload}\ndecode {} {accepted} {rejected}\n",accepted+rejected,accepted+rejected)).unwrap();
}

fn bench() {
    let headers = vec![("Accept".to_string(), "application/json".to_string()); 3];
    let input = rust_encode_http_headers(&headers).unwrap();
    let rust = rust_decode_http_headers(&input).unwrap();
    let laser = decode(&input).unwrap();
    assert_eq!(rust, laser);
    let reserved = |h: &Vec<(String, String)>| {
        h.capacity() * std::mem::size_of::<(String, String)>()
            + h.iter()
                .map(|(k, v)| k.capacity() + v.capacity())
                .sum::<usize>()
    };
    let scratch = std::mem::size_of::<[u32; 1024]>() + std::mem::size_of::<[u8; 128]>();
    let mut rounds = format!(
        "owned_bytes\t{}\t{}\nspan_and_error_bytes\t0\t{}\n",
        reserved(&rust),
        reserved(&laser),
        scratch
    );
    for round in 0..10 {
        let mut times = [0; 2];
        for i in 0..2 {
            let k = (round + i) % 2;
            let start = std::time::Instant::now();
            let mut checksum = 0;
            for _ in 0..100_000 {
                let b = black_box(&input);
                let out = if k == 0 {
                    rust_decode_http_headers(b)
                } else {
                    decode(b)
                };
                checksum += black_box(out.unwrap()).len();
            }
            times[k] = start.elapsed().as_nanos();
            assert_eq!(checksum, 300000);
        }
        if round != 0 {
            rounds += &format!("headers\t{round}\t{}\t{}\n", times[0], times[1]);
        }
    }
    std::fs::write(std::env::var("AH_RESULTS").unwrap(), rounds).unwrap();
}
