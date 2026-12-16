#![allow(dead_code)]
#[path = "../src/worker_cache.rs"]
mod adapter;
#[path = "../src/cache.rs"]
mod reference;
use ash::vk;
use exact_gpu_manifest::sha256;
use std::io::Write;

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn properties() -> vk::PhysicalDeviceProperties {
    vk::PhysicalDeviceProperties {
        api_version: vk::make_api_version(0, 1, 3, 284),
        driver_version: 7,
        vendor_id: 0x5143,
        device_id: 0x0722_0001,
        pipeline_cache_uuid: [9; 16],
        ..Default::default()
    }
}
fn native(p: &vk::PhysicalDeviceProperties) -> Vec<u8> {
    let mut b = vec![];
    for w in [32u32, 1, p.vendor_id, p.device_id] {
        b.extend(w.to_le_bytes())
    }
    b.extend(p.pipeline_cache_uuid);
    b.extend(b"compiled pipelines");
    b
}

#[test]
fn cache_capture() {
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(std::env::var_os("GV_CACHE").unwrap()).unwrap(),
    );
    let p = properties();
    let bytes = native(&p);
    let saved = reference::seal(&bytes, &p);
    let words = |p: &vk::PhysicalDeviceProperties| {
        let mut b = vec![];
        for w in [p.vendor_id, p.device_id, p.driver_version, p.api_version] {
            b.extend(w.to_le_bytes())
        }
        b.extend(p.pipeline_cache_uuid);
        hex(&b)
    };
    let mut check = |p: &vk::PhysicalDeviceProperties, s: &[u8]| {
        let result = reference::open(s, p);
        assert_eq!(result, adapter::open(s, p));
        let (passed, msg) = match result {
            Ok(bytes) => (1, hex(bytes)),
            Err(m) => (0, hex(m.as_bytes())),
        };
        writeln!(out, "open {} {} {passed} {msg}", words(p), hex(s)).unwrap();
    };
    check(&p, &saved);
    for at in 0..saved.len() {
        let mut bad = saved.clone();
        bad[at] ^= 1;
        check(&p, &bad);
        check(&p, &saved[..at]);
    }
    for q in [
        vk::PhysicalDeviceProperties {
            driver_version: 8,
            ..p
        },
        vk::PhysicalDeviceProperties {
            api_version: p.api_version + 1,
            ..p
        },
        vk::PhysicalDeviceProperties { device_id: 1, ..p },
        vk::PhysicalDeviceProperties { vendor_id: 1, ..p },
        vk::PhysicalDeviceProperties {
            pipeline_cache_uuid: [8; 16],
            ..p
        },
    ] {
        check(&q, &saved);
        check(&p, &reference::seal(&bytes, &q));
    }
    for (i, m) in [
        (0, 32),
        (0, 128),
        (4, 2),
        (8, 2),
        (12, 2),
        (16, 2),
        (31, 2),
        (0, 1),
        (0, 31),
    ] {
        let mut bad = bytes.clone();
        bad[i] ^= m;
        check(&p, &reference::seal(&bad, &p));
    }
    for len in [
        0, 1, 15, 16, 23, 24, 25, 31, 32, 33, 48, 49, 50, 51, 55, 56, 63, 64, 65, 119, 120, 121,
        127, 128, 129, 255,
    ] {
        let mut payload = bytes.clone();
        payload.resize(len, 0xca);
        check(&p, &reference::seal(&payload, &p));
    }
    for len in [
        0, 1, 15, 16, 23, 24, 25, 31, 32, 33, 48, 49, 50, 51, 55, 56, 63, 64, 65, 119, 120, 121,
        127, 128, 129, 255,
    ] {
        let mut payload = bytes.clone();
        payload.resize(len, 0xca);
        let record = reference::seal(&payload, &p);
        assert_eq!(record, adapter::seal(&payload, &p));
        writeln!(out, "seal {} {} {}", words(&p), hex(&payload), hex(&record)).unwrap();
    }
    for code in [
        0,
        1,
        2,
        3,
        4,
        5,
        -1,
        -2,
        -3,
        -4,
        -5,
        -6,
        -7,
        -8,
        -9,
        -10,
        -11,
        -12,
        -13,
        -1000000000,
        -1000000001,
        1000001003,
        -1000001004,
        -1000003001,
        -1000011001,
        -1000012000,
        -1000023000,
        -1000023001,
        -1000023002,
        -1000023003,
        -1000023004,
        -1000023005,
        -1000158000,
        -1000174001,
        -1000255000,
        1000268000,
        1000268001,
        1000268002,
        1000268003,
        -1000299000,
        -1000338000,
        1000482000,
        -1000069000,
        -1000072003,
        -1000161000,
        -1000257000,
        1000297000,
        -15,
        6,
        i32::MIN,
        i32::MAX,
    ] {
        let code = vk::Result::from_raw(code);
        let msg = reference::refused_by_driver(code);
        assert_eq!(msg, adapter::refused_by_driver(code));
        writeln!(out, "driver {} {}", code.as_raw(), hex(msg.as_bytes())).unwrap();
    }
    for limit in [0, 1, 10, 71, 72, 73, 1 << 26, usize::MAX] {
        let n = usize::MAX - limit;
        let msg = reference::too_long_to_save(n, limit);
        assert_eq!(msg, adapter::too_long_to_save(n, limit));
        assert_eq!(reference::room(limit), adapter::room(limit));
        writeln!(
            out,
            "save {n} {limit} {} {}",
            reference::room(limit),
            hex(msg.as_bytes())
        )
        .unwrap();
    }
    for loaded in [false, true] {
        for created in [0, 1, 2, 3, u64::MAX] {
            for hits in [0, 1, 2, 3, u64::MAX] {
                let a = reference::PipelineCacheReport {
                    loaded,
                    created,
                    hits,
                    ..Default::default()
                }
                .warm();
                let b = adapter::PipelineCacheReport {
                    loaded,
                    created,
                    hits,
                    ..Default::default()
                }
                .warm();
                assert_eq!(a, b);
                writeln!(out, "warm {} {created} {hits} {}", loaded as u8, a as u8).unwrap();
            }
        }
    }
    for (n, len, limit) in [
        (10, 9, 9),
        (9, 9, 9),
        (10, 4, 10),
        (10, 10, 9),
        (0, 0, 0),
        (1, 0, 0),
        (0, 1, 1),
        (1, 1, 1),
        (130, 1, 129),
        (8192, 8, 8192),
        (8193, 8192, 8192),
        (8201, 3, 8202),
    ] {
        let run = |f: fn(&[u8], u64, u64) -> Result<Vec<u8>, String>| f(&vec![1; n], len, limit);
        let a = run(reference::check_reader);
        let b = run(adapter::check_reader);
        assert_eq!(a, b);
        let (count, m) = match a {
            Ok(v) => (v.len(), "-".into()),
            Err(m) => (0, hex(m.as_bytes())),
        };
        writeln!(out, "read {n} {len} {limit} {count} {m}").unwrap();
    }
}

// A second comparison varies every identity word, body, digest and version.
// Report the first differing input, including the deterministic case number.
#[test]
fn cache_generated() {
    let mut x = 0xf4c5e8a9u32;
    let mut random = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        x
    };
    let mut pairs = 0usize;
    let mut reads = 0usize;
    let cases: usize = std::env::var("GV_CASES").map_or(1_000_000, |n| n.parse().unwrap());
    for i in 0..cases {
        let mut p = properties();
        p.driver_version = random();
        p.api_version = random();
        p.vendor_id = random();
        p.device_id = random();
        for u in &mut p.pipeline_cache_uuid {
            *u = (random() >> 24) as u8;
        }
        let mut payload = native(&p);
        let k = random() as usize % 130;
        payload.resize(k, (random() >> 24) as u8);
        if i % 9 == 0 && k > 0 {
            payload[random() as usize % k] ^= 1;
        }
        let mut saved = reference::seal(&payload, &p);
        assert_eq!(saved, adapter::seal(&payload, &p), "seal {i} {payload:?}");
        let at = random() as usize % saved.len();
        match i % 7 {
            0 => saved.truncate(at),
            1 => saved[at] ^= 1,
            2 => p.pipeline_cache_uuid[at % 16] ^= 1,
            3 => {
                saved[at] ^= 0x80;
                let n = saved.len() - 32;
                let h = sha256(&saved[..n]);
                saved[n..].copy_from_slice(&h);
            }
            4 => saved.push(0),
            5 => {}
            _ => saved[at] = (random() >> 24) as u8,
        }
        assert_eq!(
            reference::open(&saved, &p),
            adapter::open(&saved, &p),
            "open {i} {saved:?}"
        );
        pairs += 1;
        let size = saved.len() as u64;
        let (reported, limit) = match i % 6 {
            0 => (size, size),
            1 => (0, size.saturating_sub(1)),
            2 => (size + 1, size),
            3 => (0, 0),
            4 => (size / 2, size + 8),
            _ => (u64::MAX, size),
        };
        assert_eq!(
            reference::check_reader(&saved, reported, limit),
            adapter::check_reader(&saved, reported, limit),
            "read {i} {reported} {limit} {saved:?}"
        );
        reads += 1;
    }
    println!("cache pairs {pairs} reads {reads}");
}

// Force an interrupted body read and an interrupted probe. Record the
// actual byte count, error text and unread tail of each scripted file.
#[test]
fn cache_read_faults() {
    use std::io::{Error, ErrorKind, Read};
    struct File<'a>(&'a [u8]);
    impl Read for File<'_> {
        fn read(&mut self, dst: &mut [u8]) -> std::io::Result<usize> {
            if dst.is_empty() || self.0.is_empty() {
                return Ok(0);
            }
            let op = self.0[0];
            self.0 = &self.0[1..];
            match op {
                b'i' => Err(ErrorKind::Interrupted.into()),
                b'e' => Err(Error::other("scripted failure")),
                b'u' => Err(ErrorKind::UnexpectedEof.into()),
                b'z' => Ok(0),
                byte => {
                    dst[0] = byte;
                    Ok(1)
                }
            }
        }
    }
    let mut compared = 0;
    for script in [
        "iabciz", "iaibicid", "ie", "iiui", "ae", "abu", "abcieu", "abciiu", "abcizx", "abczx",
        "abcid", "iibcd", "zabc",
    ] {
        for limit in 0..=5 {
            let mut stock = File(script.as_bytes());
            let mut other = File(script.as_bytes());
            let expected = reference::check_io(&mut stock, limit);
            let actual = adapter::check_io(&mut other, limit);
            assert_eq!(actual, expected, "script {script} limit {limit}");
            assert_eq!(stock.0, other.0, "script {script} limit {limit}");
            compared += 1;
        }
    }
    println!("reader faults {compared}");
}

// Anonymous pages are zero-initialized on demand. The size guard
// on each side must refuse without reading or allocating a 4 GiB body.
#[cfg(all(any(target_os = "linux", target_os = "macos"), target_pointer_width = "64"))]
#[test]
fn cache_wide_length() {
    use std::ffi::c_void;
    unsafe extern "C" {
        fn mmap(p: *mut c_void, n: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut c_void;
        fn munmap(p: *mut c_void, n: usize) -> i32;
    }
    #[cfg(target_os = "macos")]
    const MAP_ANON: i32 = 0x1000;
    #[cfg(target_os = "linux")]
    const MAP_ANON: i32 = 0x20;
    const MAP_PRIVATE: i32 = 2;
    const PROT_READ: i32 = 1;
    let size = (1usize << 32) + 72;
    let p = properties();
    // SAFETY: private, anonymous, read-only mapping, all slices expire
    // before unmapping. The mapping fits in an isize on this target.
    unsafe {
        let ptr = mmap(std::ptr::null_mut(), size, PROT_READ, MAP_PRIVATE | MAP_ANON, -1, 0);
        assert_ne!(ptr as isize, -1);
        assert!(!ptr.is_null());
        for len in [64 * 1024 * 1024 + 1, size - 73, size - 72, size - 71, size] {
            let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), len);
            assert_eq!(reference::open(bytes, &p), adapter::open(bytes, &p));
        }
        assert_eq!(munmap(ptr, size), 0);
    }
}
