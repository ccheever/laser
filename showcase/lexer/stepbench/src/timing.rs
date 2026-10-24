// @ref LLP 0002.003#36-benchmark-discipline — interleave rounds; rotate arms; one batch visits every site in order
use crate::{
    inputs::{fingerprint, Set},
    native::{stepbench_empty, Step, ARMS},
};
use lexer_common::Token;
use std::{hint::black_box, process::Command, time::Instant};

pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn utc() -> String {
    let result = Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .expect("date -u");
    assert!(result.status.success());
    String::from_utf8(result.stdout).unwrap().trim().to_owned()
}

fn load() -> String {
    extern "C" {
        fn getloadavg(loads: *mut f64, count: i32) -> i32;
    }
    let mut loads = [0.0; 3];
    assert_eq!(unsafe { getloadavg(loads.as_mut_ptr(), 3) }, 3);
    format!("[{},{},{}]", loads[0], loads[1], loads[2])
}

// The loop, argument loads, black_box result barrier and output slot are shared.
// Allocations and the clock stay outside the batch; calls cannot be hoisted.
#[inline(never)]
fn batch(set: &Set, step: Step, records: &mut [Token]) {
    for (site, out) in set.sites.iter().zip(records.iter_mut()) {
        let result = unsafe { step(set.src.as_ptr(), site.p, out, site.line, site.line_start) };
        black_box(result);
    }
    black_box(&*records);
}

fn sample(set: &Set, step: Step, records: &mut [Token], batches: usize) -> f64 {
    let start = Instant::now();
    for _ in 0..batches {
        batch(set, step, records);
    }
    let ns = start.elapsed().as_nanos() as f64;
    black_box(&*records);
    ns / batches as f64
}

fn stats(values: &[f64]) -> (f64, f64, f64) {
    let mut xs = values.to_vec();
    xs.sort_unstable_by(f64::total_cmp);
    let n = xs.len();
    let median = if n.is_multiple_of(2) {
        (xs[n / 2 - 1] + xs[n / 2]) / 2.0
    } else {
        xs[n / 2]
    };
    (median, xs[0], xs[(9 * n).div_ceil(10) - 1])
}

pub fn run(sets: &[Set], selected: &str, rounds: usize, input: &str) {
    let mut first = true;
    for set in sets
        .iter()
        .filter(|s| selected == "all" || s.name == selected)
    {
        let mut records = vec![Token::default(); set.sites.len()];
        for (_, step) in ARMS {
            for _ in 0..5 {
                batch(set, step, &mut records);
            }
        }
        // One shared repetition count, large enough for the fastest arm as well.
        let mut batches = 1;
        loop {
            let fastest = ARMS
                .iter()
                .map(|(_, step)| sample(set, *step, &mut records, batches))
                .fold(f64::INFINITY, f64::min);
            if fastest * batches as f64 >= 5_000_000.0 || batches == 1 << 20 {
                break;
            }
            batches *= 2;
        }
        let mut times: [Vec<f64>; 4] = std::array::from_fn(|_| Vec::with_capacity(rounds));
        for round in 0..rounds {
            let timestamp = utc();
            let loads = load();
            for position in 0..3 {
                let arm = (round + position) % 3;
                let (name, step) = ARMS[arm];
                let ns = sample(set, step, &mut records, batches);
                times[arm].push(ns);
                println!("{{\"kind\":\"sample\",\"arm\":{},\"set\":{},\"round\":{},\"order\":{},\"timestamp_utc\":{},\"load_avg\":{},\"batch\":{},\"calls\":{},\"identifier_bytes\":{},\"ns_batch\":{},\"ns_call\":{},\"ns_identifier_byte\":{}}}", quote(name), quote(set.name), round+1, position+1, quote(&timestamp), loads, batches, set.sites.len(), set.ident_bytes, ns, ns/set.sites.len() as f64, ns/set.ident_bytes as f64);
                if first {
                    eprintln!("MILESTONE first timings {}", utc());
                    first = false;
                }
            }
            let empty = sample(set, stepbench_empty, &mut records, batches);
            times[3].push(empty);
            println!("{{\"kind\":\"sample\",\"arm\":\"boundary-empty\",\"set\":{},\"round\":{},\"order\":4,\"timestamp_utc\":{},\"load_avg\":{},\"batch\":{},\"calls\":{},\"identifier_bytes\":{},\"ns_batch\":{},\"ns_call\":{},\"ns_identifier_byte\":{}}}", quote(set.name), round+1, quote(&timestamp), loads, batches, set.sites.len(), set.ident_bytes, empty, empty/set.sites.len() as f64, empty/set.ident_bytes as f64);
        }
        let baseline = stats(&times[2]).0;
        for (arm, name) in ["proved-1", "proved-2", "armb-step", "boundary-empty"]
            .iter()
            .enumerate()
        {
            let (median, min, p90) = stats(&times[arm]);
            println!("{{\"kind\":\"summary\",\"arm\":{},\"set\":{},\"file\":{},\"rounds\":{},\"batch\":{},\"calls\":{},\"identifier_bytes\":{},\"spaces_consumed\":{},\"bytes_consumed\":{},\"input_bytes\":{},\"input_fnv1a64\":\"{:016x}\",\"ns_median\":{},\"ns_min\":{},\"ns_p90\":{},\"ns_call_median\":{},\"ns_call_min\":{},\"ns_call_p90\":{},\"ns_identifier_byte_median\":{},\"ns_identifier_byte_min\":{},\"ns_identifier_byte_p90\":{},\"time_over_armb\":{}}}", quote(name), quote(set.name), quote(input), rounds, batches, set.sites.len(), set.ident_bytes, set.skipped_spaces, set.ident_bytes + set.skipped_spaces, set.len, fingerprint(&set.src[..set.len]), median, min, p90, median/set.sites.len() as f64, min/set.sites.len() as f64, p90/set.sites.len() as f64, median/set.ident_bytes as f64, min/set.ident_bytes as f64, p90/set.ident_bytes as f64, median/baseline);
        }
    }
}
