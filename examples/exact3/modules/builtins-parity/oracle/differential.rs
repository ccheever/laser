// Run in the registry, which depends on the original crate and serde_json.
mod audit_port;
mod sample;
use audit_port as k;
use exact_builtins_parity as r;
use serde_json::{from_slice, to_vec};

fn payload(wire: &[u8]) -> Option<Vec<u8>> {
    let mut buf = vec![0; wire.len()];
    let mut spans = [0; 8];
    let mask = k::k::bi_unpack(wire, &mut spans, &mut buf).unwrap();
    if mask == u32::MAX {
        return None;
    }
    let part = |i: usize| &buf[spans[i] as usize..(spans[i] + spans[i + 1]) as usize];
    let mut out = vec![0; 128 + 6 * buf.len()];
    let n = k::k::bi_pack(part(0), part(2), part(4), part(6), mask, &mut out).unwrap();
    assert_ne!(n, u32::MAX, "{wire:?}");
    out.truncate(n as usize);
    Some(out)
}
fn main() {
    let mut x: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let grants = ["https".into(), "a9".into(), "z".into()].into();
    let mut a = r::WakeLockSession::new(r::WakeLockBackend::AppleIdleTimer);
    let mut b = k::WakeLockSession::new(k::WakeLockBackend::AppleIdleTimer);
    // Exercise the production session at full page size and with the
    // same allocator protocol forced to rotate at 2,048 words.
    let mut paged = k::WakeLockSession::new(k::WakeLockBackend::AppleIdleTimer);
    paged.page_words = 2048;
    let mut ids = vec![];
    let mut count = 0;
    for i in 0..1_000_000usize {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let scheme = [
            "", "HTTPS", "a9", "1", "Z", "é", "a+b-c.d", "x\0", "tel", "file", "α",
        ][x % 11];
        let tail = ["", ":", ":\n", "://", ":\0", "\r", ":😀"][(x >> 8) % 7];
        let url = format!("{scheme}{tail}{i}");
        if i % 251 == 0 {
            let n = [4095, 4096, 4097, 8192][x % 4];
            let prefix = "A".repeat(n);
            let long = format!("{prefix}{scheme}{tail}{i}");
            let grants = [
                format!("{}{scheme}", "a".repeat(n)),
                "a".repeat(n),
                "b".repeat(n),
            ]
            .into();
            assert_eq!(
                format!("{:?}", r::dispatch_open_url(&long, &grants, |_| Ok(()))),
                format!("{:?}", k::dispatch_open_url(&long, &grants, |_| Ok(()))),
                "{i} {long:?}"
            );
        }
        let host = |_: &str| {
            if x & 16 == 0 {
                Ok(())
            } else {
                Err(i.to_string())
            }
        };
        let open = || format!("{:?}", k::dispatch_open_url(&url, &grants, host));
        let expected = format!("{:?}", r::dispatch_open_url(&url, &grants, host));
        assert_eq!(expected, open(), "{i} {url:?}");
        sample::probe(i, "open", "bi_scheme", &expected, open);
        macro_rules! share {
            ($m:ident) => {
                format!(
                    "{:?}",
                    $m::validate_share_payload(&$m::SharePayload {
                        title: (x & 1 != 0).then(|| i.to_string()),
                        text: (x & 2 != 0).then(String::new),
                        url: (x & 4 != 0).then(|| url.clone()),
                        png_bytes: (x & 8 != 0).then(|| x.to_be_bytes().to_vec())
                    })
                )
            };
        }
        let expected = share!(r);
        assert_eq!(expected, share!(k), "{i} {x}");
        sample::probe(i, "share", "bi_share", &expected, || share!(k));
        if i < 50000 || (i >= 100000 && x & 3 < 2) {
            let t = a.acquire();
            assert_eq!(t, b.acquire(), "{i}");
            assert_eq!(t, paged.acquire(), "{i} paged");
            ids.push(t.unwrap());
        } else {
            let t = if i < 100000 {
                i as u64 - 49999
            } else if x & 4 == 0 {
                ids[x % ids.len()]
            } else {
                x as u64
            };
            let ok = a.release(t);
            assert_eq!(ok, b.release(t), "{i} {t}");
            assert_eq!(ok, paged.release(t), "{i} {t} paged");
        }
        assert_eq!(a.is_os_lock_active(), b.is_os_lock_active(), "{i}");
        assert_eq!(
            a.is_os_lock_active(),
            paged.is_os_lock_active(),
            "{i} paged"
        );
        sample::probe(i, "wake", "bi_active", &a.is_os_lock_active(), || {
            b.is_os_lock_active()
        });
        let label = [
            "apple-idle-timer",
            "android-keep-screen-on",
            "web-screen-wake-lock",
            "windows-execution-state",
            "linux-xdg-inhibit-portal",
        ][x % 5];
        let prefix = format!("{}{}", " ".repeat(i % 11), "\n".repeat(i % 5));
        let mut tag = match (x >> 9) % 6 {
            0 => format!(r#"{prefix}"{label}""#),
            1 => format!(r#"{prefix}{{"{label}":null}}"#),
            2 => format!(r#"{prefix}{{"{label}":{i}}}"#),
            3 => format!("{prefix}[{i}]"),
            _ => format!(r#"{prefix}"{label}{i}""#),
        }
        .into_bytes();
        if x % 13 == 0 {
            tag[prefix.len() + 1] = i as u8;
        }
        macro_rules! backend {
            ($m:ident) => {
                from_slice::<$m::WakeLockBackend>(&tag)
                    .map(|v| to_vec(&v).unwrap())
                    .map_err(|e| e.to_string())
            };
        }
        let expected = backend!(r);
        assert_eq!(expected, backend!(k), "{i} {tag:?}");
        if expected.is_ok() {
            sample::probe(i, "backend", "bi_parse_backend", &expected, || backend!(k));
        }
        let v = x & 255;
        let mut wire = match (x >> 12) % 10 {
            0 => format!(r#"["{i}",null,"a\n",[0,{v}]]"#),
            1 => format!(r#"{{"title":"{i}","title":null}}"#),
            2 => format!(r#"{{"png_bytes":[{v},{}],"url":"{i}"}}"#, x % 260),
            3 => format!(r#"{{"title":"{i}\uD800"}}"#),
            4 => format!(r#"{{"text":"{i}\u0001\u0800\uDBFF\uDFFF"}}"#),
            5 => format!(r#"{{"text":"{i}\x"}}"#),
            6 => format!(
                r#"{{"url":"{i}","extra":{}-1.4e2{}}}"#,
                "[".repeat(v),
                "]".repeat(v)
            ),
            7 => format!(r#"[null,"{i}",null]"#),
            _ => format!("{{\n\"text\":\"{i}\", \"png_bytes\":[]}}"),
        }
        .into_bytes();
        if i % 17 == 0 {
            wire.insert(3, (i / 17) as u8);
        }
        macro_rules! structured {
            ($m:ident) => {
                from_slice::<$m::SharePayload>(&wire)
                    .map(|p| to_vec(&p).unwrap())
                    .map_err(|e| e.to_string())
            };
        }
        let expected = structured!(r);
        assert_eq!(expected, structured!(k), "{i} {wire:?}");
        if expected.is_ok() {
            sample::probe(i, "payload", "bi_transfer", &expected, || structured!(k));
        }
        let exp = from_slice::<r::SharePayload>(&wire)
            .ok()
            .map(|p| to_vec(&p).unwrap());
        assert_eq!(exp, payload(&wire), "{i} {wire:?}");
        count += 1;
    }
    sample::report();
    for label in ["open", "share", "wake", "backend", "payload"] {
        println!("{label} {count}")
    }
}
