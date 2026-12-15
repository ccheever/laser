use super::*;
use exact_store_api::{Batch, Operation::*, Refusal};
use journal::Files;

pub(crate) fn status(e: Refusal) -> u32 {
    match e {
        Refusal::CannotRecover(s) if s == "required file bytes are missing" => 269,
        Refusal::Busy => 11,
        Refusal::Full => 262,
        Refusal::HostFailure(_) => 263,
        Refusal::AccessDenied(_) => 264,
        other => codecs::status(other),
    }
}

pub(crate) fn fields(log: log::Log) -> [u64; 5] {
    [
        log.end,
        log.record_bytes,
        log.number,
        log.through,
        log.previous.into(),
    ]
}

fn begin(name: &str, i: usize) {
    codecs::case(name, i);
    println!("\tvar s: FixedArray[u64, 10]=fixed_new()\n\tvar op: u32=0");
}

fn result(code: u32, data: &[u64]) {
    println!("\tif op!={code}: return false");
    for (i, n) in data.iter().enumerate() {
        println!("\tif s[{i}]!={n}: return false");
    }
    println!("\treturn true");
}

fn repair(i: usize, end: u64, extent: u64, keep: u64, fault: Option<(usize, u32)>) {
    let mut files = Files {
        fault,
        ..Default::default()
    };
    let log = log::Log {
        end,
        record_bytes: 30,
        number: 8,
        through: 5,
        previous: 107,
    };
    let answer = log::repair(&mut files, 0, extent, keep, log);
    begin("repair", i);
    for (j, n) in fields(log).iter().enumerate() {
        println!("\ts[{j}]={n}");
    }
    let call = |token, code| {
        println!("\top=sw_log_repair(edit state: s.as_mut_slice(), token: {token}, status: {code}, extent: {extent}, keep: {keep}, rule: 0)")
    };
    call(0, 0);
    for (j, (op, _, length, code, _)) in files.calls.iter().enumerate() {
        let want = if *op == 5 && *length != keep { 7 } else { *op };
        println!(
            "\tif op!={want} or s[6]!={} or s[7]!={length}: return false",
            j + 1
        );
        call(j + 1, *code);
    }
    match answer {
        Ok(Some(log)) => result(0, &fields(log)),
        Ok(None) => result(10, &[]),
        Err(e) if e.during_repair => result(status(e.refusal), &[]),
        Err(e) => {
            assert_eq!(e.refusal, Refusal::Full);
            result(6, &[])
        }
    }
}

fn initialize(i: usize, epoch: u64, number: u64, fault: Option<(usize, u32)>) -> Option<Vec<u8>> {
    let mut files = Files {
        fault,
        ..Default::default()
    };
    let answer = log::initialize(&mut files, 0, epoch, number);
    begin("initialize", i);
    println!("\tvar b: FixedArray[u8, 4096]=fixed_new()\n\tb[4095]=2");
    let call = |token, code| {
        println!("\top=sw_log_initialize(edit state: s.as_mut_slice(), token: {token}, status: {code}, epoch: {epoch}, number: {number}, edit page: b.as_mut_slice())")
    };
    call(0, 0);
    for (j, (op, _, n, code, _)) in files.calls.iter().enumerate() {
        println!(
            "\tif op!={op} or s[6]!={} or s[7]!={n}: return false",
            j + 1
        );
        if *op == 3 {
            if let Some(b) = &files.slots[0] {
                println!(
                    "\tif sa_compare(a: b.as_slice().take(36), b: {})!=0: return false",
                    literal(&b[..36])
                );
                println!("\tfor j in 36..<4096:\n\t\tif b[j]!=0: return false");
            }
        }
        call(j + 1, *code);
    }
    match answer {
        Ok(log) => result(0, &fields(log)),
        Err(Refusal::Full) if files.calls.is_empty() => result(6, &[]),
        Err(e) => result(status(e), &[]),
    }
    files.slots[0].take()
}

fn head(i: usize, b: Option<Vec<u8>>, reserved: bool, fault: Option<(usize, u32)>) {
    let mut files = Files {
        slots: [b, None],
        fault,
        ..Default::default()
    };
    let answer = log::head(&mut files, 0, reserved);
    begin("loghead", i);
    println!("\tvar b: FixedArray[u8, 4096]=fixed_new()");
    let call = |token, code, n, size| {
        println!("\top=sw_log_head(edit state: s.as_mut_slice(), token: {token}, status: {code}, length: {n}, data: b.as_slice().take({size}), reserved: {reserved})")
    };
    call(0, 0, 0, 0);
    for (j, (op, _, n, code, bytes)) in files.calls.iter().enumerate() {
        println!("\tif op!={op} or s[6]!={}: return false", j + 1);
        if *op == 2 {
            println!("\tif s[7]!={n}: return false");
        }
        for (k, &v) in bytes.iter().enumerate() {
            if v != 0 {
                println!("\tb[{k}]={v}");
            }
        }
        call(j + 1, *code, *n, bytes.len());
    }
    match answer {
        Ok(Some(h)) => result(0, &[h.epoch, h.first, log::previous(&h).into(), h.extent]),
        Ok(None) => result(10, &[]),
        Err(e) => result(status(e), &[]),
    }
}

fn frame(i: usize, start: u64, batch: &Batch) {
    let log = log::Log {
        end: start,
        number: 8,
        through: 5,
        previous: 0xfe67777f,
        record_bytes: 300,
    };
    let (b, crc, total) = log::encode(batch, &log, 9);
    let count = log::measure(batch).1;
    codecs::case("frame", i);
    println!("\tvar f: FixedArray[u64, 2]=fixed_new()\n\tvar c: FixedArray[u32, 3]=fixed_new()\n\tvar b: FixedArray[u8, {}]=fixed_new()",b.len());
    println!("\tif not sw_measure(edit total: f.as_mut_slice(), begin: true, key: 0, value: 0): return false");
    for (key, value) in batch.entries() {
        println!("\tif not sw_measure(edit total: f.as_mut_slice(), begin: false, key: {}, value: {}): return false",key.len(),value.map_or(0,|v| v.len()));
    }
    println!("\tif f[0]!={total} or f[1]!={count}: return false");
    println!(
        "\tif sw_framed_length(start: {start}, bytes: f[0])!={}: return false",
        b.len()
    );
    println!("\tif not sw_frame_begin(edit cursor: c.as_mut_slice(), edit dst: b.as_mut_slice(), start: {start}, total: f[0], number: 9, through: 5, previous: {}): return false",log.previous);
    for (key, value) in batch.entries() {
        println!("\tif not sw_frame_entry(edit cursor: c.as_mut_slice(), edit dst: b.as_mut_slice(), key: {}, value: {}, deleted: {}): return false",literal(key),literal(value.unwrap_or_default()),value.is_none());
    }
    println!("\tif not sw_frame_end(edit cursor: c.as_mut_slice(), edit dst: b.as_mut_slice()): return false\n\tif c[2]!={crc}: return false");
    println!(
        "\treturn sa_compare(a: b.as_slice(), b: {})==0",
        literal(&b)
    );
}

pub fn tests() {
    codecs::case("arch", 0);
    let expected = format::crc32_instructions().is_some();
    let arm = cfg!(target_arch = "aarch64");
    #[cfg(target_arch = "x86_64")]
    let available = std::arch::is_x86_feature_detected!("sse4.2");
    #[cfg(target_arch = "aarch64")]
    let available = std::arch::is_aarch64_feature_detected!("crc");
    println!("\treturn sw_ieee_instructions(arm: {arm}, available: {available})=={expected}");
    let mut i = 0;
    for (end, extent, keep) in [
        (4096, 4096, 4096),
        (4140, 4140, 4140),
        (4140, 8600, 8192),
        (4140, 9000, 4140),
        (u64::MAX, u64::MAX, u64::MAX),
    ] {
        repair(i, end, extent, keep, None);
        i += 1;
    }
    for j in 0..3 {
        for code in 1..=5 {
            repair(i, 4140, 9000, 4140, Some((j, code)));
            i += 1;
        }
    }
    let good = initialize(0, 8, 79, None).unwrap();
    initialize(1, 0, 0, None);
    initialize(2, u64::MAX, u64::MAX - 1, None);
    initialize(3, 10, u64::MAX, None);
    let mut i = 0;
    for j in 0..2 {
        for code in 1..=5 {
            initialize(i + 4, 0, 1, Some((j, code)));
            head(i, Some(good.clone()), true, Some((j, code)));
            i += 1;
        }
    }
    for reserved in [false, true] {
        let mut add = |bytes| {
            head(i, bytes, reserved, None);
            i += 1;
        };
        add(None);
        for n in [0, 1, 12, 16, 35, 36, 4095, 4096, 4097] {
            add(Some(vec![0; n]));
            let mut b = good.clone();
            b.resize(n, 0);
            add(Some(b));
        }
        for j in [0, 10, 16, 24, 32, 36, 4095] {
            let mut b = good.clone();
            b[j] ^= 1;
            add(Some(b));
        }
        for (kind, unit) in LATER {
            let mut b = good.clone();
            b[10] = kind;
            b[11] = unit;
            let sum = format::checksum(&[&b[..12]]);
            b[12..16].copy_from_slice(&sum.to_le_bytes());
            add(Some(b));
        }
    }
    let batch = Batch::new([
        Put(vec![1], vec![6; 17]),
        Delete(vec![8]),
        Put(vec![4], vec![]),
    ])
    .unwrap();
    for (i, start) in [4096, 4097, 8110, 8122, 8123, 8159, 8164, 8187, 8191]
        .into_iter()
        .enumerate()
    {
        frame(i, start, &batch);
    }
    frame(9, 4096, &Batch::default());
    frame(10, 8188, &Batch::new([Put(vec![4], random(8250))]).unwrap());
}
