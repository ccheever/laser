//! [inferred] Shared validation boundary and CLI; see ../../CONTRACT.md.
// @ref LLP 0002.003#36-benchmark-discipline — identical timing and byte accounting for every arm
use std::{env, fs, hint::black_box, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub valid: bool,
    pub bytes_consumed: usize,
}

/// [inferred] Safety: the input pointer must address n+64 immutable readable
/// bytes for the entire call; padding contents are arbitrary and are not input.
pub type Validator = unsafe fn(*const u8, usize) -> Outcome;

/// # Safety
/// [inferred] The caller must satisfy `Validator`'s readable-buffer contract.
pub unsafe fn std_validate(src: *const u8, n: usize) -> Outcome {
    let result = std::str::from_utf8(unsafe { std::slice::from_raw_parts(src, n) });
    Outcome {
        valid: result.is_ok(),
        bytes_consumed: result.map_or_else(|error| error.valid_up_to(), |_| n),
    }
}

pub fn padded(input: &[u8], seed: u64) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(input.len() + 64);
    bytes.extend_from_slice(input);
    let mut state = seed;
    for _ in 0..64 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        bytes.push((state >> 32) as u8);
    }
    bytes
}

pub fn json_string(value: &str) -> String {
    let mut result = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            c if c < ' ' => result.push_str(&format!("\\u{:04x}", c as u32)),
            c => result.push(c),
        }
    }
    result.push('"');
    result
}

pub fn run(arm: &str, validate: Validator, implementation: Option<&str>) {
    if let Err(error) = cli(arm, validate, implementation) {
        eprintln!("{error}");
        std::process::exit(2);
    }
}

fn cli(arm: &str, validate: Validator, implementation: Option<&str>) -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let usage = "usage: --check <file> | --bench <file> --iters N [--warmup W]";
    if args.len() < 2 || !matches!(args[0].as_str(), "--check" | "--bench") {
        return Err(usage.into());
    }
    let check = args[0] == "--check";
    let mut iters = None;
    let mut warmup = 10usize;
    let mut saw_warmup = false;
    let mut index = 2;
    while index < args.len() {
        let value: usize = args
            .get(index + 1)
            .ok_or(usage)?
            .parse()
            .map_err(|_| usage)?;
        match args[index].as_str() {
            "--iters" if iters.is_none() && value > 0 => iters = Some(value),
            "--warmup" if !saw_warmup => {
                warmup = value;
                saw_warmup = true;
            }
            _ => return Err(usage.into()),
        }
        index += 2;
    }
    if check && args.len() != 2 {
        return Err(usage.into());
    }
    if !check && iters.is_none() {
        return Err(usage.into());
    }
    let input = fs::read(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
    let n = input.len();
    let src = padded(&input, 0x81f0_9876_2345_abcd);
    assert!(src.len() >= n && src.len() - n >= 64);
    let call = || unsafe { black_box(validate(black_box(src.as_ptr()), black_box(n))) };
    let expected = call();
    if check {
        if let Some(name) = implementation {
            eprintln!("simdutf implementation: {name}");
        }
        println!("{}", if expected.valid { "valid" } else { "invalid" });
        return Ok(());
    }
    for _ in 0..warmup {
        call();
    }
    // @ref LLP 0002.003#36-benchmark-discipline — amortize clock resolution without hoisting validation
    let mut batch = 1usize;
    loop {
        let started = Instant::now();
        for _ in 0..batch {
            call();
        }
        if started.elapsed().as_nanos() >= 200_000 || batch == 1 << 20 {
            break;
        }
        batch *= 2;
    }
    let iters = iters.unwrap();
    let mut times = Vec::with_capacity(iters);
    for _ in 0..iters {
        let mut outcome = expected;
        let started = Instant::now();
        for _ in 0..batch {
            outcome = call();
        }
        let elapsed = started.elapsed().as_nanos();
        if outcome != expected {
            return Err("validation result changed between iterations".into());
        }
        times.push(elapsed as f64 / batch as f64);
    }
    times.sort_unstable_by(f64::total_cmp);
    // [inferred] Nearest-rank quantiles keep the per-call batch samples auditable.
    let quantile = |percent: usize| times[(iters * percent).div_ceil(100).saturating_sub(1)];
    println!(
        "{{\"arm\":{},\"file\":{},\"bytes\":{},\"bytes_consumed\":{},\"ns_median\":{},\"ns_min\":{},\"ns_p90\":{},\"iters\":{},\"batch\":{},\"valid\":{}}}",
        json_string(arm),
        json_string(&args[1]),
        n,
        expected.bytes_consumed,
        quantile(50),
        times[0],
        quantile(90),
        iters,
        batch,
        expected.valid
    );
    Ok(())
}

#[cfg(feature = "laser")]
pub mod laser;
#[cfg(feature = "proto")]
pub mod proto;
#[cfg(feature = "simdutf")]
pub mod simdutf;
