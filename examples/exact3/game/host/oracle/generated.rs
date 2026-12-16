//! Independent, reproducible public API comparisons against the stock Rust crate.
use super::*;
use std::fmt::Write;

pub(super) fn refusal(code: u32, name: &str) -> String {
    let mut dst = vec![0; name.len() + 128];
    let len = ffi::gh_refusal(code, name.as_bytes(), &mut dst).unwrap();
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}

fn check_queue(q: &mut [u8], stock: &mut InputQueue<()>, out: &mut [u8]) {
    let expected = stock.occupancy();
    let got = ffi::gh_occupancy(q).unwrap();
    assert_eq!(
        (got.entries as usize, got.post_bytes as usize),
        (expected.entries, expected.post_bytes)
    );
    let n = ffi::gh_snapshot(q, out).unwrap() as usize;
    assert_eq!(stock.snapshot().unwrap(), &out[..n]);
}

fn envelope(seed: &mut u64, i: usize, text: &[u8], dst: &mut Vec<u8>) {
    dst.clear();
    let kind = i % 16;
    let count = if kind == 0 {
        (i / 16) % 67
    } else {
        (next(seed) >> 32) as usize % 5 + 1
    };
    let flag = if next(seed) >> 62 == 0 { 0 } else { 128 };
    dst.push(flag | count as u8);
    for j in 0..count {
        let tag = (next(seed) >> 32) % 6;
        let part = match tag {
            0 | 1 => {
                dst.extend_from_slice(&(u32::MAX - tag as u32).to_le_bytes());
                continue;
            }
            2 => &[][..],
            3 if kind == 1 => &[0x80, 0xff][..],
            _ if j == 0 => text,
            _ => b"\0\nx\x01",
        };
        dst.extend_from_slice(&(part.len() as u32).to_le_bytes());
        dst.extend_from_slice(part);
    }
    match kind {
        2 => dst[0] = (i / 16) as u8,
        3 => dst.truncate((next(seed) >> 32) as usize % dst.len()),
        4 => dst.push(0),
        5 => dst[1..5].copy_from_slice(&(next(seed) as u32).to_le_bytes()),
        6 => {
            let at = (next(seed) >> 32) as usize % dst.len();
            dst[at] ^= 0xff;
        }
        _ => {}
    }
}

pub fn compare() {
    let mut seed = 0x871fed54u64;
    let mut q = vec![0; 66916];
    let mut out = vec![0; 65797];
    let mut wire = Vec::new();
    let mut scratch = vec![0; MAX_RECORD_BYTES];
    let mut published = scratch.clone();
    let mut text = String::new();
    let mut pixels = Vec::new();
    let mut runs = 0;
    let mut accepted = 0;
    let mut invalid = 0;
    for i in 0usize..1_000_000 {
        let start = seed;
        text.clear();
        let marks = [
            "",
            "\x01origin:",
            "\x01origin:tool\x01",
            "\x01origin:wake\x01",
            "\x01origin:\x01",
            "\x01Origin:tool\x01",
            "\x01origin:x\x01",
            "\x01",
        ];
        text.push_str(marks[i % marks.len()]);
        for _ in 0..(next(&mut seed) >> 60) {
            let v = next(&mut seed) >> 32;
            text.push(match v % 9 {
                0 => '\x01',
                1 => '\n',
                2 => '\0',
                3 => '\r',
                4 => '"',
                5 => '\\',
                _ => char::from_u32((v % 0x110000) as u32).unwrap_or('λ'),
            });
        }
        if i % 65536 < 3 {
            text = "a".repeat(65535 + i % 65536);
        }
        let input = text.as_bytes();
        envelope(&mut seed, i, input, &mut wire);
        let format = [
            Format::Rgba8Unorm,
            Format::Bgra8Unorm,
            Format::Bgra8UnormSrgb,
        ][i % 3];
        pixels.clear();
        for _ in 0..(next(&mut seed) >> 58) {
            pixels.push((next(&mut seed) >> 32) as u8);
        }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (rank, body) = Origin::read(&text);
            let mark = ffi::gh_origin(input).unwrap();
            assert_eq!(mark.rank, rank as u32);
            assert_eq!(&text[mark.body as usize..], body);

            let mut k_pixels = pixels.clone();
            let mut stock_pixels = pixels.clone();
            let read = rgba_readback(format, &mut stock_pixels);
            let ok = ffi::gh_rgba_readback(format as u32, &mut k_pixels).unwrap();
            assert_eq!(ok, read.is_ok());
            if let Err(e) = read {
                assert_eq!(e.0, refusal(6, ""));
            }
            assert_eq!(stock_pixels, k_pixels);

            let mut stock = InputQueue::<()>::default();
            let status = stock.admit(Input::Post {
                at: HostTime(start),
                text: &text,
            });
            q[..8].fill(0);
            let code = ffi::gh_admit(&mut q, start, 1, 0, input).unwrap();
            assert_eq!(status.is_ok(), code == 0);
            if let Err(e) = status {
                assert_eq!(e.0, refusal(code, ""));
            }
            check_queue(&mut q, &mut stock, &mut out);

            let code = ffi::gh_restore(&mut q, &wire).unwrap();
            match InputQueue::<()>::restore(&wire) {
                Ok(mut rust) => {
                    assert_eq!(code, 0);
                    check_queue(&mut q, &mut rust, &mut out);
                    accepted += 1;
                }
                Err(e) => {
                    assert_eq!(code, 5);
                    assert_eq!(e.0, refusal(code, ""));
                }
            }

            let mut stage = ffi::gh_stage().unwrap();
            let staged = ffi::gh_write_str(&mut stage, &mut scratch, input).unwrap();
            let mut rec = ffi::gh_record().unwrap();
            let mut rust = Record::default();
            let mut doc = String::new();
            let label = if i % 3 == 0 { &text[..] } else { "item" };
            let answer = rust.write(start, label, &mut doc, |w| {
                let r = w.write_str(&text);
                assert_eq!(r.is_ok(), staged);
                r
            });
            let status = ffi::gh_write(
                &mut rec,
                start,
                label.as_bytes(),
                stage,
                &scratch,
                staged,
                &mut published,
            )
            .unwrap();
            match answer {
                Ok(Some(n)) => {
                    assert_eq!(status, 0);
                    assert_eq!(n, rec.sequence);
                }
                Err(e) => {
                    assert_eq!(status, 1);
                    assert_eq!(e.0, refusal(9, label));
                }
                _ => unreachable!(),
            }
            assert_eq!(&published[..rec.length as usize], doc.as_bytes());

            // Rust's &str entries cannot receive malformed UTF-8. Check the
            // byte boundary separately and exercise invalid snapshot posts above.
            if std::str::from_utf8(&pixels).is_err() {
                invalid += 1;
                assert_eq!(ffi::gh_origin(&pixels).unwrap().rank, 4);
                let mut s = ffi::gh_stage().unwrap();
                assert!(!ffi::gh_write_str(&mut s, &mut scratch, &pixels).unwrap());
            }
        }));
        if let Err(err) = result {
            eprintln!("input {i} seed {start:#x} text {text:?} wire {wire:?} format {format:?} pixels {pixels:?}");
            std::panic::resume_unwind(err)
        }
        runs += 1;
    }
    println!("generated {runs} each origin readback admit restore snapshot write_str write, {accepted} valid restores, {invalid} invalid UTF-8 checks");
}
