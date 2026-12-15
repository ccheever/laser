//! Seeded checks against both the public reference and its private
//! codec. Every trial constructs a record, then cuts or damages it.
#![allow(dead_code, unused_imports)]
include!(env!("SW_FORMAT"));
include!("adapter/codec.rs");
use exact_store_web::native as web;

const SEED: u64 = 0xb10c_1ea5_ebad_f00d;
struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn damage(&mut self, data: &mut Vec<u8>) {
        let n = self.next() as usize % data.len();
        match self.next() % 8 {
            0 => data.truncate(n),
            1 => data[n] ^= 1 << (self.next() % 8),
            2 => data.push(self.next() as u8),
            3 => data[n] = self.next() as u8,
            _ => {}
        }
    }
}

fn one(r: &mut Stream, i: u32) {
    let a = r.next();
    let b = r.next();
    let c = r.next();
    let d = r.next();
    slot_generated::check(Stream(a ^ d), i);
    let tag = i as u8;
    let mut h = format::header(tag);
    let mut dst = [0xa5; 16];
    assert!(k::sw_header(tag, &mut dst).unwrap());
    assert_eq!(h, dst);
    let from = if i & 256 == 0 { 1 } else { a as u8 };
    if i & 512 != 0 {
        h[8] = from;
        h[9] = if i & 1024 == 0 { 0 } else { b as u8 };
        h[11] = if i & 2048 == 0 { 12 } else { c as u8 };
        let sum = format::checksum(&[&h[..12]]);
        h[12..].copy_from_slice(&sum.to_le_bytes());
    }
    r.damage(&mut h);
    assert_eq!(
        format::kind(&h),
        k::outcome(k::sw_kind(&h).unwrap()),
        "header {h:?}"
    );
    assert_eq!(
        web::header_version(&h),
        u16::try_from(k::sw_header_version(&h).unwrap()).ok(),
        "{h:?}"
    );
    let mut edit = h.clone();
    let after = d as u8;
    let expected = web::change_header(&mut h, from, after);
    assert_eq!(
        expected,
        k::outcome(k::sw_change_header(&mut edit, from, after).unwrap()),
        "{edit:?}"
    );
    assert_eq!(edit, h);

    let mut random = [0; 160];
    for part in random.chunks_exact_mut(8) {
        part.copy_from_slice(&r.next().to_le_bytes());
    }
    let mut key = match i % 64 {
        0 => vec![],
        1 => b"\x00exact-store\x00".to_vec(),
        2 => vec![0xff; 1024],
        3 => vec![0x80; 1025],
        _ => random[..(a % 80) as usize].to_vec(),
    };
    if i % 64 == 1 {
        key.extend_from_slice(&random[..(b % 14) as usize]);
    }
    let value = (b & 3 != 0).then_some(&random[80..80 + (c % 81) as usize]);
    let mut entry = Vec::new();
    format::encode_entry(&mut entry, &key, value);
    let mut bytes = vec![0xa5; entry.len()];
    let n =
        k::sw_encode_entry(&key, value.unwrap_or_default(), value.is_none(), &mut bytes).unwrap();
    assert_eq!(n as usize, entry.len());
    assert_eq!(entry, bytes);
    if i % 8 == 0 {
        entry[2..6].copy_from_slice(&(d as u32).to_le_bytes());
    }
    r.damage(&mut entry);
    let mut rest = entry.as_slice();
    let result = format::decode_entry(&mut rest);
    let mut fields = [0; 2];
    let taken = k::sw_decode_entry(&entry, &mut fields).unwrap() as usize;
    assert_eq!(entry.len() - rest.len(), taken, "entry {entry:?}");
    assert_eq!(result.is_some(), taken != 0, "entry {entry:?}");
    if let Some((key, value)) = result {
        assert_eq!(
            fields,
            [key.len() as u32, value.map_or(u32::MAX, |v| v.len() as u32)],
            "{entry:?}"
        );
        let end = 6 + key.len();
        assert_eq!(key, &entry[6..end]);
        if let Some(v) = value {
            assert_eq!(v, &entry[end..taken]);
        }
    }
    let split = entry.len() / 2;
    let (left, right) = entry.split_at(split);
    assert_eq!(
        web::crc32(&[left, right]),
        k::sw_crc_eight(k::sw_crc_eight(0, left).unwrap(), right).unwrap(),
        "{entry:?}"
    );
    assert_eq!(
        format::checksum(&[left, right]),
        k::sw_checksum(k::sw_checksum(0, left).unwrap(), right).unwrap(),
        "{entry:?}"
    );

    let selector = web::Selector {
        partition: k::join(a, b),
        store: k::join(c, d),
    };
    let mut s = web::selector_bytes(selector);
    let mut output = [0xa5; 64];
    assert!(k::sw_selector_bytes(a, b, c, d, &mut output).unwrap());
    assert_eq!(s, output);
    r.damage(&mut s);
    let mut ids = [0; 4];
    let decoded = k::outcome(k::sw_read_selector(&s, &mut ids).unwrap()).map(|_| web::Selector {
        partition: k::join(ids[0], ids[1]),
        store: k::join(ids[2], ids[3]),
    });
    assert_eq!(web::read_selector(&s), decoded, "selector {s:?}");

    let values = a & 1 == 0;
    let mut run = web::run_header(selector.store, b, values);
    assert!(k::sw_run_header(c, d, b, values, &mut output).unwrap());
    assert_eq!(run, output);
    r.damage(&mut run);
    let wanted = b ^ u64::from(i % 7 == 0);
    let kind = values ^ (i % 5 == 0);
    assert_eq!(
        web::run_file(&run, selector.store, wanted, kind),
        k::outcome(k::sw_run_file(&run, c, d, wanted, kind).unwrap()).map(drop),
        "run {run:?}"
    );

    let logs = [
        if i & 1 != 0 { a as u32 } else { 0 },
        if i & 2 != 0 { b as u32 } else { 0 },
    ];
    let next = c as u32;
    let mut manifest = web::manifest_shown(a, b, next, logs).unwrap();
    let mut target = [0xa5; 184];
    assert!(k::sw_manifest_shown(a, b, next, logs[0], logs[1], &mut target).unwrap());
    assert_eq!(manifest, target);
    r.damage(&mut manifest);
    let mut words = [0; 12];
    let decoded = k::outcome(k::sw_manifest_files(&manifest, &mut words).unwrap()).map(|_| {
        (
            words[0],
            words[6..6 + words[5] as usize]
                .iter()
                .map(|&n| n as u32)
                .collect(),
            [words[3] as u32, words[4] as u32],
            words[1],
            words[2] as u32,
        )
    });
    assert_eq!(
        web::manifest_files(&manifest),
        decoded,
        "manifest {manifest:?}"
    );
    let expected = web::manifest_logs(&manifest, logs, d);
    let ok = k::sw_manifest_logs(&manifest, logs[0], logs[1], d, &mut target).unwrap();
    assert_eq!(
        expected.as_deref(),
        ok.then_some(target.as_slice()),
        "{manifest:?}"
    );
    let expected = web::manifest_with(&manifest, logs, d, c, next);
    let ok = k::sw_manifest_with(&manifest, logs[0], logs[1], d, c, next, &mut target).unwrap();
    assert_eq!(
        expected.as_deref(),
        ok.then_some(target.as_slice()),
        "{manifest:?}"
    );
}

mod clock_trace;
mod slot_generated;
fn main() {
    clock_trace::verify();
    let mut r = Stream(SEED);
    let mut passed = 0;
    for i in 0..1_000_000 {
        let state = r.0;
        if let Err(failure) =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| one(&mut r, i)))
        {
            eprintln!("first differing trial {i}, initial seed {SEED:#x}, trial state {state:#x}");
            std::panic::resume_unwind(failure);
        }
        passed += 1;
    }
    println!("{SEED} {passed}");
}
