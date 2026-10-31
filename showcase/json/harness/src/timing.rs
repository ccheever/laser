// [inferred] Batched per-call samples, preallocated workspaces and checked results.
// @ref LLP 0002.003#36-benchmark-discipline — no I/O, allocation or projection in timing
use crate::{Arm, Engine, implementation, json_string, padded};
use std::{env, fs, hint::black_box, time::Instant};

pub fn cli() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--spec-cases") {
        if args.len() != 3 {
            return Err("usage: --spec-cases CORPUS_LIST DIRECTORY".into());
        }
        return crate::spec_dump::export_cases(&args[1], &args[2]);
    }
    if args.first().map(String::as_str) == Some("--spec-dump") {
        if args.len() != 3 {
            return Err("usage: --spec-dump CASE_LIST DIRECTORY".into());
        }
        return crate::spec_dump::dump(&args[1], &args[2]);
    }
    if args.first().map(String::as_str) == Some("--differential") {
        let path = args.get(1).ok_or("--differential requires an input list")?;
        return crate::differential::run(path);
    }
    if args.len() < 2 || !matches!(args[0].as_str(), "--check" | "--bench") {
        return Err("usage: json-harness --check|--bench FILE --arm a-rust|b-simdjson|c-o3|c-o0|d-words|d-separate|p-stage2 --tier 1|2|3 [--stage full|index|serial|grammar|convert] [--iters N --warmup W] | --differential LIST (d-* implement tier 2 only; p-stage2 tier 3 only)".into());
    }
    let check = args[0] == "--check";
    let mut arm = Arm::Rust;
    let mut tier = 3;
    let mut stage = 0;
    let mut iters = 31;
    let mut warmup = 10;
    let mut i = 2;
    while i < args.len() {
        let value = args.get(i + 1).ok_or("missing option value")?;
        match args[i].as_str() {
            "--arm" => arm = Arm::parse(value)?,
            "--tier" => tier = value.parse().map_err(|_| "bad tier")?,
            "--stage" => {
                stage = match value.as_str() {
                    "full" => 0,
                    "index" => 1,
                    "serial" => 2,
                    "ondemand" => 3,
                    "grammar" => 4,
                    "convert" => 5,
                    _ => return Err("bad stage".into()),
                }
            }
            "--iters" => iters = value.parse::<usize>().map_err(|_| "bad iters")?,
            "--warmup" => warmup = value.parse::<usize>().map_err(|_| "bad warmup")?,
            _ => return Err(format!("unknown option {}", args[i])),
        }
        i += 2;
    }
    if !(1..=3).contains(&tier)
        || !arm.supports(tier)
        || iters == 0
        || (stage == 3 && (tier != 1 || arm != Arm::Simdjson))
        || (arm == Arm::Stage2O3 && tier != 3)
        || ((stage == 1 || stage == 2)
            && (tier != 3 || !matches!(arm, Arm::Rust | Arm::Simdjson | Arm::Stage2O3)))
        || ((stage == 4 || stage == 5) && (tier != 3 || arm != Arm::Stage2O3))
    {
        return Err("invalid tier/stage/iteration combination".into());
    }
    let input = fs::read(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
    if input.len() > crate::MAX_BYTES {
        return Err("input exceeds 64 MiB contract".into());
    }
    let n = input.len();
    let src = padded(&input, 0x89ab_cdef_0123_4567, 0);
    let mut engine = Engine::new(arm, tier, n);
    let full_valid = engine.run(&src, n, 0);
    if matches!(stage, 2 | 4 | 5) {
        if !full_valid {
            return Err("serial-stage profiling requires a fully valid document".into());
        }
        assert!(engine.run(&src, n, 1));
        if stage == 5 {
            assert!(engine.run(&src, n, 4));
            engine.prepare_conversion_profile();
        }
    }
    let expected = engine.run(&src, n, stage);
    if check {
        let projection = if expected && stage == 0 {
            engine.projection()
        } else {
            vec![]
        };
        // FNV is display-only; differential equality compares every projection byte.
        let hash = projection.iter().fold(0xcbf29ce484222325u64, |h, &c| {
            (h ^ u64::from(c)).wrapping_mul(0x100000001b3)
        });
        let error = if expected {
            "SUCCESS".to_owned()
        } else {
            engine.error()
        };
        println!(
            "{{\"arm\":{},\"tier\":{},\"valid\":{},\"projection_bytes\":{},\"projection_fnv64\":\"{:016x}\",\"error\":{}}}",
            json_string(arm.name()),
            tier,
            expected,
            projection.len(),
            hash,
            json_string(&error)
        );
        return Ok(());
    }
    let mut call = || black_box(engine.run(black_box(&src), black_box(n), stage));
    for _ in 0..warmup {
        assert_eq!(call(), expected);
    }
    let mut batch = 1;
    loop {
        let start = Instant::now();
        for _ in 0..batch {
            black_box(call());
        }
        if start.elapsed().as_nanos() >= 200_000 || batch == 1 << 20 {
            break;
        }
        batch *= 2;
    }
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let start = Instant::now();
        let mut result = expected;
        for _ in 0..batch {
            result = call();
        }
        let elapsed = start.elapsed().as_nanos() as f64 / batch as f64;
        if result != expected {
            return Err("result changed during measurement".into());
        }
        samples.push(elapsed);
    }
    samples.sort_unstable_by(f64::total_cmp);
    let q = |p: usize| samples[(iters * p).div_ceil(100).saturating_sub(1)];
    println!(
        "{{\"arm\":{},\"tier\":{},\"stage\":{},\"file\":{},\"bytes\":{},\"bytes_consumed\":{},\"valid\":{},\"ns_median\":{},\"ns_min\":{},\"ns_p90\":{},\"batch\":{},\"iters\":{},\"implementation\":{},\"prototype_string_leaf\":{}}}",
        json_string(arm.name()),
        tier,
        stage,
        json_string(&args[1]),
        n,
        if expected {
            n.to_string()
        } else {
            "null".into()
        },
        expected,
        q(50),
        samples[0],
        q(90),
        batch,
        iters,
        json_string(&implementation()),
        json_string(env!("JSON_PROTOTYPE_LEAF"))
    );
    Ok(())
}
