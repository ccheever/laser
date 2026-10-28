//! Small exhaustive device search for the GEMM example. No optimizer heuristics.
use laser_tile::lowered::MatmulLowering;
use laser_tile::*;
use std::{collections::BTreeMap, error::Error};
mod gemm_reference;

fn main() -> std::result::Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let usage = "tune_gemm FILE --param NAME=INT ... --search NAME=v1,v2,... [--runs N] [--epochs N]; search MATMUL=mpp,simdgroup,scalar and THREADS=128,64,32";
    let path = args.first().ok_or(usage)?;
    let mut fixed = BTreeMap::<String, String>::new();
    let mut axes = Vec::<(String, Vec<String>)>::new();
    let mut runs = 25;
    let mut epochs = 3;
    let mut i = 1;
    while i < args.len() {
        let flag = &args[i];
        let value = args.get(i + 1).ok_or(usage)?;
        match flag.as_str() {
            "--param" | "--search" => {
                let (name, values) = value.split_once('=').ok_or(usage)?;
                if fixed.contains_key(name) || axes.iter().any(|(n, _)| n == name) {
                    return Err("duplicate schedule dimension".into());
                }
                if flag == "--param" {
                    fixed.insert(name.into(), values.into());
                } else {
                    axes.push((name.into(), values.split(',').map(str::to_owned).collect()));
                }
            }
            "--runs" => runs = value.parse()?,
            "--epochs" => epochs = value.parse()?,
            _ => return Err(usage.into()),
        }
        i += 2;
    }
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return Err("set LASER_TILE_DEVICE=1 to run device schedule search".into());
    }
    if !(20..=10000).contains(&runs) || !(1..=10).contains(&epochs) {
        return Err("use 20..=10000 runs per epoch and 1..=10 epochs".into());
    }
    let mut candidates = vec![fixed];
    for (name, values) in axes {
        let mut next = Vec::new();
        for candidate in candidates {
            for v in &values {
                let mut c = candidate.clone();
                c.insert(name.clone(), v.clone());
                next.push(c);
            }
        }
        if next.len() > 128 {
            return Err("search is limited to 128 candidates".into());
        }
        candidates = next;
    }
    let source = std::fs::read_to_string(path)?;
    let kernel = parse(&source)?;
    let mut references = BTreeMap::new();
    let mut best: Option<(f64, BTreeMap<String, String>)> = None;
    for mut candidate in candidates {
        let matmul = candidate.remove("MATMUL").unwrap_or_else(|| "mpp".into());
        let threads: usize = candidate
            .remove("THREADS")
            .unwrap_or_else(|| "128".into())
            .parse()?;
        let parameters = candidate
            .iter()
            .map(|(n, v)| Ok((n.clone(), v.parse()?)))
            .collect::<std::result::Result<Parameters, std::num::ParseIntError>>()?;
        let kind = match matmul.as_str() {
            "scalar" => MatmulLowering::Scalar,
            "simdgroup" => MatmulLowering::Simdgroup,
            "mpp" => MatmulLowering::Mpp,
            _ => return Err("MATMUL must be mpp, simdgroup, or scalar".into()),
        };
        let instance = instantiate(&kernel, &parameters)?;
        let program = match lower(
            &instance,
            LoweringOptions {
                threads_per_threadgroup: threads,
                matmul: kind,
            },
        )
        .and_then(|p| {
            check(&p)?;
            Ok(p)
        }) {
            Ok(p) => p,
            Err(e) => {
                println!(
                    "{{\"status\":\"rejected\",\"parameters\":{parameters:?},\"matmul\":{matmul:?},\"threads\":{threads},\"code\":{:?}}}",
                    e.code
                );
                continue;
            }
        };
        let mut buffers = synthetic_buffers(&instance);
        let shape = [parameters["M"], parameters["N"], parameters["K"]];
        if let std::collections::btree_map::Entry::Vacant(entry) = references.entry(shape) {
            entry.insert(gemm_reference::reference(&instance, &buffers)?);
        }
        let reference = &references[&shape];
        let envelopes = BTreeMap::from([(
            "C".into(),
            Envelope::Tolerance {
                absolute: 0.002,
                relative: 0.0002,
            },
        )]);
        let mut samples_us = Vec::new();
        let mut warmups = Vec::new();
        let mut loads_before = Vec::new();
        let mut loads_after = Vec::new();
        let mut maximum_error = 0.0f64;
        let mut checked_elements = 0;
        // A single warmed epoch can inherit a different device state from CPU
        // reference work or the preceding schedule. Retain independent epochs
        // and rank the pooled median; do not select a lucky first observation.
        for _ in 0..epochs {
            let measured = benchmark_device(&program, &mut buffers, runs)?;
            let checked = compare_outputs(&instance, reference, &buffers, &envelopes)?;
            maximum_error = maximum_error.max(checked.maximum_absolute_error);
            checked_elements = checked.elements;
            samples_us.extend(measured.samples_seconds.iter().map(|s| s * 1e6));
            warmups.push(measured.warmup_runs);
            loads_before.push(measured.load_before);
            loads_after.push(measured.load_after);
        }
        let mut sorted = samples_us.clone();
        sorted.sort_by(f64::total_cmp);
        let median = (sorted[(sorted.len() - 1) / 2] + sorted[sorted.len() / 2]) * 0.5;
        let total_runs = samples_us.len();
        let flops = 2.0 * parameters["M"] as f64 * parameters["N"] as f64 * parameters["K"] as f64;
        println!(
            "{{\"status\":\"measured\",\"unofficial\":true,\"machine\":\"Studio B, shared\",\"parameters\":{parameters:?},\"matmul\":{matmul:?},\"threads\":{threads},\"collectives\":{},\"threadgroup_bytes\":{},\"runs\":{total_runs},\"runs_per_epoch\":{runs},\"epochs\":{epochs},\"warmups\":{warmups:?},\"warmup_min_seconds_per_epoch\":0.25,\"median_us\":{median},\"TFLOP_s\":{},\"samples_us\":{samples_us:?},\"epoch_loads_before\":{loads_before:?},\"epoch_loads_after\":{loads_after:?},\"checked_elements\":{checked_elements},\"max_abs_error\":{maximum_error},\"envelope\":\"0.002 + 0.0002*abs(reference)\",\"reference\":\"full-output ascending-K fp32, separate multiply/add\",\"clock\":\"MTLCommandBuffer GPUStartTime/GPUEndTime; one dispatch/sample\"}}",
            program.matrix_operations(),
            program.threadgroup_bytes(),
            flops / median / 1e6
        );
        candidate.insert("MATMUL".into(), matmul);
        candidate.insert("THREADS".into(), threads.to_string());
        if best.as_ref().is_none_or(|(t, _)| median * 1e-6 < *t) {
            best = Some((median * 1e-6, candidate));
        }
    }
    let (seconds, parameters) = best.ok_or("no eligible candidate")?;
    println!(
        "{{\"status\":\"best\",\"median_us\":{},\"schedule\":{parameters:?},\"unofficial\":true}}",
        seconds * 1e6
    );
    Ok(())
}
