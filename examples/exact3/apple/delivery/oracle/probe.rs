include!(env!("BINDINGS"));
use exact_apple_delivery::*;
use std::{ffi::c_void, hint::black_box, ptr};
const HEX: &[u8] = b"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
fn bytes(s: &[u8]) -> String {
    format!(
        "b\"{}\"",
        s.iter().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
unsafe fn error(h: *mut c_void) -> Vec<u8> {
    let mut n = 0;
    let p = exact_delivery_error(h, &mut n);
    std::slice::from_raw_parts(p, n).to_vec()
}
unsafe fn run(h: *mut c_void, op: u32, bad: u32, b: &[u8], extra: &[u8], path: &[u8]) -> Vec<u8> {
    let loan = |v: &[u8], bit| {
        if bad & bit != 0 {
            ptr::null()
        } else {
            v.as_ptr()
        }
    };
    let (p, q, r) = (loan(b, 1u32), loan(extra, 2u32), loan(path, 4u32));
    let mut o = b.as_ptr();
    let mut n = 1;
    let host = match op {
        0 => exact_delivery_open(p, b.len()),
        1 => exact_delivery_open_bootstrap(
            p,
            b.len(),
            q,
            extra.len(),
            r,
            path.len(),
            ptr::null(),
            1,
            0,
        ),
        _ => {
            let ok = match op {
                2 => exact_delivery_open_asset(h, p, b.len(), &mut o, &mut n),
                3 => exact_delivery_report_unhealthy(h, p, b.len(), 0, &mut o, &mut n),
                4 => exact_delivery_stage_metadata(h, p, b.len(), 0, &mut o, &mut n),
                5 => exact_delivery_activate(h, 1, p, b.len()),
                6 => {
                    exact_delivery_stage_blob_file(h, 1, p, b.len(), q, extra.len(), r, path.len())
                }
                7 => exact_delivery_apply_update(h, p, b.len(), 0),
                _ => unreachable!(),
            };
            assert!(!ok);
            if op <= 4 {
                assert!(o.is_null() && n == 0);
            }
            h
        }
    };
    let answer = error(host);
    if op < 2 {
        exact_delivery_close(host)
    }
    answer
}
fn main() {
    unsafe {
        let mode = std::env::args().nth(1).unwrap();
        if mode == "control" {
            assert!(del_prior(1).unwrap());
            assert_eq!(ad_window(4294967297).unwrap(),65536);
            let mut document=AdDocument{size:4294967297,..Default::default()};
            let mut text=[0;96];
            assert_eq!(ad_document(7,true,0,1,&mut document,b"x",&mut text).unwrap(),16);
            assert_eq!(&text[..document.error as usize],exact_delivery::Error::OversizedMetadata {
                bytes:4294967297, limit:exact_delivery::host::BUNDLE_JSON_LIMIT
            }.to_string().as_bytes());
            assert_eq!(ad_open(false, 0, b"", b"", b"", b"").unwrap(), 3);
            assert_eq!(
                ad_step(2, true, 0, b"x", b"", b"", &mut [0; 32], &mut [0; 32]).unwrap(),
                102
            );
            assert_eq!(ad_file_error(b"x",b"e",&mut []).unwrap(),21);
            assert_eq!(ad_file(true, true).unwrap(), 106);
            assert_eq!(ad_finish(1, true, true, true).unwrap(), 2);
            let mut state=AdPublication::default();
            assert_eq!(ad_publish(&mut state,1,true,true,true,11,&mut [0;64]).unwrap(),2);
            assert_eq!(state.reply,11);
            assert!(ad_handle(true, false, false).unwrap());
            assert!(ad_clock(true, 1).unwrap());
            let mut msg = [0; 64];
            let n = ad_error(3, &mut msg).unwrap();
            let h = exact_delivery_open(ptr::null(), 0);
            assert_eq!(error(h), &msg[..n as usize]);
            exact_delivery_close(h);
            return;
        }
        if mode == "bench" {
            for i in 0..15 {
                let mut pair = [0; 3];
                for k in 0..3 {
                    let t = (i + k) % 3;
                    let begin = std::time::Instant::now();
                    for _ in 0..20000 {
                        let s = black_box(HEX);
                        if t == 1 {
                            let mut d = [0; 32];
                            assert_eq!(
                                ad_step(5, true, 0, s, &[], &[], &mut d, &mut [0; 32]).unwrap(),
                                105
                            );
                            black_box(d);
                        } else {
                            black_box(
                                exact_delivery::decode_hex(std::str::from_utf8(s).unwrap())
                                    .unwrap(),
                            );
                        }
                    }
                    pair[t] = begin.elapsed().as_nanos();
                }
                println!("{} {} {}", pair[0], pair[1], pair[2]);
            }
            return;
        }
        let h = exact_delivery_open(ptr::null(), 0);
        if mode == "vectors" {
            for op in 0..8 {
                for (bad, s) in [
                    (1, &b"x"[..]),
                    (0, b""),
                    (0, b"\xff"),
                    (0, b"abc"),
                    (0, HEX),
                ] {
                    if op == 0 && bad == 0 && !s.is_empty() {
                        continue;
                    }
                    let previous = 7;
                    assert!(!exact_delivery_apply_update(h, ptr::null(), 0, 0));
                    let err = run(h, op, bad, s, b"", b"");
                    println!("ad_case(op: {op}, bad: {bad}, previous: {previous}, s: {}, blob: b\"\", path: b\"\", expected: {})",bytes(s),bytes(&err));
                }
            }
            for (op, blob, path) in [
                (1, &b"x"[..], &b"dir"[..]),
                (1, b"\xff", b"dir"),
                (1, b"x", b"\xff"),
                (6, HEX, b""),
                (6, HEX, b"\xff"),
            ] {
                let err = run(h, op, 0, HEX, blob, path);
                println!("ad_case(op: {op}, bad: 0, previous: 3, s: {}, blob: {}, path: {}, expected: {})",bytes(HEX),bytes(blob),bytes(path),bytes(&err));
            }
        } else {
            for path in ["missing/sub/file", "missing/🧪", "nul\0path"] {
                let expected = run(h, 6, 0, HEX, HEX, path.as_bytes());
                let detail = std::fs::File::open(path).unwrap_err().to_string();
                let mut buf = [0; 256];
                let n = ad_file_error(path.as_bytes(), detail.as_bytes(), &mut buf).unwrap();
                assert_eq!(expected, &buf[..n as usize], "{path:?}");
            }
            assert!(!exact_delivery_open_asset(h,ptr::null(),1,ptr::null_mut(),ptr::null_mut()));
            let mut seed = 71827u64;
            let mut count = 0;
            let mut last = 1;
            let mut buf = [b'a'; 65];
            for i in 0..1_000_000 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                buf[..64].copy_from_slice(HEX);
                let pos = ((seed >> 32) % 64) as usize;
                if i % 3 != 0 {
                    buf[pos] = (seed >> 12) as u8
                }
                let n = if i % 4 == 0 { (seed % 66) as usize } else { 64 };
                let b = &buf[..n];
                let expected = run(h, 1, 0, b"x", b, b"dir");
                let rc = ad_open(true, 8, b"x", b, b"dir", b"").unwrap();
                let mut msg = [0; 64];
                let len = ad_error(rc, &mut msg).unwrap();
                assert_eq!(expected, &msg[..len as usize], "bootstrap {b:?}");
                let utf = std::str::from_utf8(b);
                let good = utf.ok().and_then(exact_delivery::decode_hex);
                let bad = (n != 0 && i % 41 == 0) as u32;
                let mut d = [0; 32];
                let code = ad_step(5, true, bad, b, &[], &[], &mut d, &mut [0; 32]).unwrap();
                if let Some(want) = good.filter(|_| bad == 0) {
                    assert_eq!((code, d), (105, want), "{b:?}");
                } else {
                    assert_eq!(
                        code,
                        if bad == 1 {
                            1
                        } else if utf.is_err() {
                            2
                        } else {
                            8
                        },
                        "{b:?}"
                    );
                }
                for op in [2, 3, 4, 5, 6, 7] {
                    let rc = ad_step(op, false, bad, b, b, b"", &mut d, &mut [0; 32]).unwrap();
                    let expected = run(h, op, bad, b, b, b"");
                    let mut msg = [0; 64];
                    let len = ad_error(if rc == 0 { last } else { rc }, &mut msg).unwrap();
                    assert_eq!(expected, &msg[..len as usize], "op {op} {b:?}");
                    if rc != 0 {
                        last = rc;
                    }
                }
                count += 1;
            }
            println!("bootstrap, digest and failed-host operations 2 through 7 each {count}");
        }
        exact_delivery_close(h);
    }
}
