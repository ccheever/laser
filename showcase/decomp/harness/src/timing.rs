// @ref LLP 0002.003#36-benchmark-discipline — batched calls and reused caller output
use crate::{Arm, Pack, quote, run, run_validated};
use std::{env, fs, hint::black_box, time::Instant};

pub fn cli() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--spec-dump") {
        return crate::differential::dump(
            args.get(1).ok_or("--spec-dump LIST DIRECTORY")?,
            args.get(2).ok_or("--spec-dump LIST DIRECTORY")?,
        );
    }
    if args.first().map(String::as_str) == Some("--stats") {
        return crate::stats::stats(args.get(1).ok_or("--stats PACK")?);
    }
    if args.first().map(String::as_str) == Some("--differential") {
        return crate::differential::run(args.get(1).ok_or("--differential LIST")?);
    }
    if args.len() < 2 || !matches!(args[0].as_str(), "--check" | "--bench") {
        return Err("usage: decomp-harness --check|--bench PACK [--arm a-rust|b-safe|b-strict|b-fast|c-o3|c-o0|d-words|d-words2] [--raw ORIGINAL] [--iters 9 --warmup 3 --extra-cap 0] | --differential LIST".into());
    }
    let check = args[0] == "--check";
    let (mut arm, mut iters, mut warmup, mut extra_cap) = (Arm::Rust, 9usize, 3usize, 0usize);
    let mut raw = None;
    let mut i = 2;
    while i < args.len() {
        let value = args.get(i + 1).ok_or("option needs value")?;
        match args[i].as_str() {
            "--arm" => arm = Arm::parse(value)?,
            "--iters" => iters = value.parse().map_err(|_| "bad iters")?,
            "--warmup" => warmup = value.parse().map_err(|_| "bad warmup")?,
            "--extra-cap" => extra_cap = value.parse().map_err(|_| "bad extra-cap")?,
            "--raw" => raw = Some(fs::read(value).map_err(|e| e.to_string())?),
            _ => return Err(format!("unknown {}", args[i])),
        }
        i += 2;
    }
    if iters == 0 || extra_cap > 4096 {
        return Err("invalid iters/capacity".into());
    }
    let pack = Pack::read(&args[1])?;
    let cap = pack.blocks.iter().map(|b| b.decoded).max().unwrap() + extra_cap;
    let mut dst = vec![0u8; cap];
    let (mut offset, mut hash) = (0usize, 0xcbf29ce484222325u64);
    for block in &pack.blocks {
        let buf = &mut dst[..block.decoded + extra_cap];
        // [inferred] Raw safe acceptance permits some malformed blocks. The unchecked
        // API is authorized only by strict validation, outside the timed closure.
        if arm == Arm::Fast
            && run(Arm::Parse, &block.src, buf, block.decoded) != block.decoded as i32
        {
            return Err(
                "unchecked fast decoding requires a strictly valid independent block".into(),
            );
        }
        // [inferred] Immutable compressed bytes cannot change after these checks.
        let expected = run(Arm::Safe, &block.src, buf, block.decoded);
        if expected != block.decoded as i32 {
            return Err("reference rejected or changed decoded size".into());
        }
        let result = unsafe { run_validated(arm, &block.src, buf, block.decoded) };
        if result != expected {
            return Err(format!("{} rejected generated block", arm.name()));
        }
        if !arm.diagnostic() {
            if let Some(raw) = &raw {
                if raw.get(offset..offset + block.decoded) != Some(&buf[..block.decoded]) {
                    return Err("decoded bytes differ from corpus".into());
                }
            }
            for &x in &buf[..block.decoded] {
                hash = (hash ^ x as u64).wrapping_mul(0x100000001b3);
            }
        }
        offset += block.decoded;
    }
    if raw.as_ref().is_some_and(|r| r.len() != offset) {
        return Err("corpus length differs".into());
    }
    if check {
        println!(
            "{{\"arm\":{},\"accepted\":true,\"bytes\":{},\"blocks\":{},\"fnv64\":\"{:016x}\",\"raw_checked\":{}}}",
            quote(arm.name()),
            pack.bytes,
            pack.blocks.len(),
            hash,
            raw.is_some()
        );
        return Ok(());
    }
    let mut call = || {
        let mut sum = 0usize;
        for block in &pack.blocks {
            let result = unsafe {
                run_validated(
                    arm,
                    black_box(&block.src),
                    black_box(&mut dst[..block.decoded + extra_cap]),
                    block.decoded,
                )
            };
            if result != block.decoded as i32 {
                panic!("result changed during timing");
            }
            sum += result as usize;
        }
        black_box(sum)
    };
    for _ in 0..warmup {
        call();
    }
    let mut batch = 1;
    loop {
        let start = Instant::now();
        for _ in 0..batch {
            call();
        }
        if start.elapsed().as_nanos() >= 500_000 || batch == 1 << 20 {
            break;
        }
        batch *= 2;
    }
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let start = Instant::now();
        for _ in 0..batch {
            call();
        }
        samples.push(start.elapsed().as_nanos() as f64 / batch as f64);
    }
    samples.sort_by(f64::total_cmp);
    let median = samples[(iters - 1) / 2];
    println!(
        "{{\"arm\":{},\"file\":{},\"bytes\":{},\"compressed_bytes\":{},\"blocks\":{},\"extra_cap\":{},\"ns_median\":{},\"ns_min\":{},\"ns_max\":{},\"gb_s\":{},\"ns_per_block\":{},\"batch\":{},\"iters\":{},\"flags\":{}}}",
        quote(arm.name()),
        quote(&args[1]),
        pack.bytes,
        pack.compressed,
        pack.blocks.len(),
        extra_cap,
        median,
        samples[0],
        samples[iters - 1],
        pack.bytes as f64 / median,
        median / pack.blocks.len() as f64,
        batch,
        iters,
        quote(env!("DECOMP_FLAGS"))
    );
    Ok(())
}
