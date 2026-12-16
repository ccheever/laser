//! @ref LLP 0046.044#a-bounded-hardware-trial — opt-in, local test.
//! No build or query path reaches this driver. Discard the whole trial
//! if any interpreter comparison fails, before calling the assembler.
#[cfg(all(test, target_arch = "aarch64", target_os = "macos"))]
mod tests;
use super::{Scratch, with_input};
use crate::jstr;
use laser_pilot::region::Region;
use laser_sunfish::blake3_hex;
use std::{
    fs,
    io::{BufWriter, Write},
    process::Command,
    time::{Duration, Instant},
};

pub(crate) fn test_region(args: &[String]) -> i32 {
    let json = args.last().is_some_and(|v| v == "--json");
    let a = if json { &args[..args.len() - 1] } else { args };
    if a.len() != 4 || a[2] != "--replay" || [0, 1, 3].iter().any(|&i| a[i].starts_with('-')) {
        eprintln!("usage: laser test-region <file.lsrk> <graph.lsrm> --replay cases [--json]");
        return 2;
    }
    match trial(&a[0], &a[1], &a[3], json) {
        Ok(()) => 0,
        Err(e) => {
            if json {
                println!("{{\"passed\":false,\"error\":{}}}", jstr(&e.to_string()));
            } else {
                eprintln!("{e}");
            }
            1
        }
    }
}

fn trial(
    file: &str,
    graph: &str,
    cases: &str,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if !cfg!(all(target_arch = "aarch64", target_os = "macos")) {
        return Err("test-region requires a Darwin arm64 host".into());
    }
    let started = Instant::now();
    let src = fs::read_to_string(file)?;
    let code = fs::read_to_string(graph)?;
    let lines = fs::read_to_string(cases)?;
    let (beam, _) = laser_syntax::compact::lower_selection(&src)?;
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    if module.has_errors() {
        return Err(module
            .diagnostics
            .iter()
            .map(|d| format!("{} {}", d.code, d.message))
            .collect::<Vec<_>>()
            .join("\n")
            .into());
    }
    let mut g = Region::parse(&module, &code)?;
    let rows = lines.lines().enumerate().filter_map(|(i, line)| {
        let text = line.split("//").next()?.trim();
        (!text.is_empty()).then_some((i + 1, text))
    });
    let count = rows.clone().count() as u64;
    if count == 0 {
        return Err("empty replay file".into());
    }
    let dir = Scratch::new()?;
    let input = dir.0.join("inputs");
    let mut stream = BufWriter::new(fs::File::create(&input)?);
    stream.write_all(&count.to_le_bytes())?;
    let mut oracles = 0u64;
    let mut steps = 0u64;
    for (i, line) in rows {
        let sample = g
            .trial_sample(line)
            .map_err(|e| format!("{cases}:{i}: {e}"))?;
        oracles += u64::from(sample.oracle);
        steps += sample.steps as u64;
        stream.write_all(&sample.bytes)?;
    }
    stream.flush()?;
    drop(stream);
    let test = g.arm64_trial()?;
    let replay = started.elapsed().as_millis();
    let build = Instant::now();
    fs::write(dir.0.join("trial.s"), test.assembly)?;
    fs::write(dir.0.join("trial.c"), test.driver)?;
    let bin = dir.0.join("trial");
    let result = Command::new("clang")
        .current_dir(&dir.0)
        .args([
            "-arch", "arm64", "-std=c11", "-O2", "trial.c", "trial.s", "-o", "trial",
        ])
        .output()?;
    if !result.status.success() {
        return Err(format!(
            "test link failed: {}",
            String::from_utf8_lossy(&result.stderr)
        )
        .into());
    }
    let build = build.elapsed().as_millis();
    let start = Instant::now();
    let status = with_input(&bin, Duration::from_secs(30), fs::File::open(input)?.into())?;
    if status != format!("{count} {steps}\n") {
        return Err(format!("incomplete hardware comparison: {status:?}").into());
    }
    let run = start.elapsed().as_millis();
    let n = test.words.len();
    let source = g.report().instructions.len();
    let linked = test
        .words
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect::<Vec<_>>();
    let name = g.name();
    let guards = test.guards;
    let branches = test.branches;
    if json {
        println!(
            r#"{{"target":"darwin-arm64","function":{},"passed":true,"test_only":true,"proved":false,"selectable":false,"cases":{count},"expected_cases":{oracles},"steps":{steps},"source_words":{source},"linked_trial_words":{n},"checked_addresses":{guards},"relocated_branches":{branches},"source_blake3":"{}","region_blake3":"{}","cases_blake3":"{}","linked_trial_blake3":"{}","compiler":{},"preflight_ms":{replay},"build_ms":{build},"trial_ms":{run}}}"#,
            jstr(name),
            blake3_hex(src.as_bytes()),
            blake3_hex(code.as_bytes()),
            blake3_hex(lines.as_bytes()),
            blake3_hex(&linked),
            jstr(laser_sunfish::COMPILER_SRC_FINGERPRINT)
        );
    } else {
        println!(
            "{name}: Darwin arm64 test only. {count} cases ({oracles} expected), {steps} instructions. {source} source words, {n} linked with adapter and checks, {guards} address checks, {branches} relocated branches. No proof or native selection."
        );
    }
    Ok(())
}
