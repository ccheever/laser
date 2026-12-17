//! @ref LLP 0046.044#a-bounded-hardware-trial — opt-in, local test.
//! No build or query path reaches this driver. Discard the whole trial
//! if any interpreter comparison fails, before calling the assembler.
#[cfg(all(test, target_arch = "aarch64", target_os = "macos"))]
mod tests;
use super::{Scratch, with_input};
use crate::jstr;
use laser_pilot::region::trial::{LIMIT, MAX_STATIC_STEPS, Trial};
use laser_sunfish::blake3_hex;
use std::path::Path;
use std::{
    fs,
    io::{BufWriter, Write},
    process::Command,
    time::{Duration, Instant},
};

// @ref LLP 0046.044.003#limit-revision — an explicit ceiling
// changes only admission of a statically bounded unchanged body.
fn options(mut flags: &[String]) -> Option<(bool, Option<u64>, Option<String>)> {
    let mut caller = None;
    let (mut json, mut exact, mut limit) = (false, false, None);
    while let Some((flag, rest)) = flags.split_first() {
        flags = rest;
        match flag.as_str() {
            "--json" if !json => json = true,
            "--exact-body" if !exact => exact = true,
            "--caller" if caller.is_none() => {
                let (v, rest) = flags.split_first()?;
                if !laser_emit_c::is_valid_symbol_prefix(v) {
                    return None;
                }
                caller = Some(v.clone());
                flags = rest;
            }
            "--exact-step-limit" if limit.is_none() => {
                let (v, rest) = flags.split_first()?;
                let value = v.parse::<u64>().ok()?;
                if !(1..=MAX_STATIC_STEPS).contains(&value) {
                    return None;
                }
                limit = Some(value);
                flags = rest;
            }
            _ => return None,
        }
    }
    if !exact && (limit.is_some() || caller.is_some())
        || caller.is_some() && limit.is_some_and(|v| v > LIMIT)
    {
        return None;
    }
    Some((json, exact.then_some(limit.unwrap_or(LIMIT)), caller))
}

pub(crate) fn test_region(args: &[String]) -> i32 {
    let (a, flags) = args.split_at(args.len().min(4));
    let Some((json, exact, caller)) = options(flags).filter(|_| {
        a.len() == 4
            && a[2] == "--replay"
            && [0, 3].iter().all(|&i| !a[i].starts_with('-'))
            && (!a[1].starts_with('-') || a[1].starts_with(crate::region_input::PLACE))
    }) else {
        eprintln!(
            "usage: laser test-region <file.lsrk> (<graph.lsrm> | --place-arm64=fn[,local=xN...][,minlen@wN]) --replay cases [--exact-body [--caller name] [--exact-step-limit N]] [--json]"
        );
        return 2;
    };
    match trial(&a[0], &a[1], &a[3], exact, caller.as_deref(), json) {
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
    exact: Option<u64>,
    caller: Option<&str>,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if !cfg!(all(target_arch = "aarch64", target_os = "macos")) {
        return Err("test-region requires a Darwin arm64 host".into());
    }
    let started = Instant::now();
    let src = fs::read_to_string(file)?;
    if graph.starts_with(crate::region_input::PLACE) && (caller.is_none() || exact.is_none()) {
        return Err("local placement requires --exact-body --caller".into());
    }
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
    let (mut g, code) = crate::region_input::read(&module, graph)?;
    if g.call_image().is_some() && (caller.is_none() || exact.is_none()) {
        return Err("private calls require --exact-body --caller".into());
    }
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
    let mut peak = 0u64;
    let mut calls = 0;
    let mut skipped = 0;
    for (i, line) in rows {
        let error = |e: String| format!("{cases}:{i}: {e}");
        if let Some(name) = caller {
            let sample = g.caller_sample(name, line).map_err(error)?;
            calls += sample.calls;
            skipped += usize::from(sample.calls == 0);
            oracles += 1;
            steps += sample.steps;
            peak = peak.max(sample.steps);
            stream.write_all(&sample.bytes)?;
        } else {
            let sample = g.trial_sample(line).map_err(error)?;
            oracles += u64::from(sample.oracle);
            steps += sample.steps as u64;
            peak = peak.max(sample.steps as u64);
            stream.write_all(&sample.bytes)?;
        }
    }
    if caller.is_some() && calls == 0 {
        return Err("no calls reached the named region".into());
    }
    stream.flush()?;
    drop(stream);
    // @ref LLP 0046.044.004#proposal — same caller unit, independent
    // links, fresh data and complete transcript consumption in each.
    let unit = caller
        .map(|name| laser_emit_c::emit::emit_field_caller(&module, name, g.name(), g.field_plan()))
        .transpose()?;
    let test = match caller {
        Some(name) => g.guarded_caller(name)?,
        None => g.arm64_trial()?,
    };
    let replay = started.elapsed().as_millis();
    let (build, run, guarded) = execute(&dir, &test, &input, count, steps, unit.as_deref())?;
    let mut detail = String::new();
    if guarded != 0 {
        return Err("unexpected static bound from guarded run".into());
    }
    if let Some(limit) = exact {
        let start = Instant::now();
        let (mut proof, candidate) = match caller {
            Some(name) => g.exact_caller(name, limit)?,
            None => g.exact_candidate_with_limit(limit)?,
        };
        let second = Scratch::new()?;
        let body = g
            .report()
            .instructions
            .iter()
            .map(|i| i.word)
            .collect::<Vec<_>>();
        if !candidate.words.ends_with(&body)
            || !proof.contains(&format!("\ndef image : Words := {body:?}\n"))
        {
            return Err("certificate and trial disagree on body".into());
        }
        // @ref LLP 0047.010.001#binding-the-destination — insist
        // on the source requests even if a shorter witness also checks.
        if let Some(linked) = g.call_image() {
            if !proof.contains(&format!("\ndef linkedImage : Words := {linked:?}\n")) {
                return Err("missing private call image".into());
            }
        }
        let proposed = proof.len();
        let events = g.event_contract();
        if let Some(e) = &events {
            proof.push_str(&e.conclusion);
        }
        if let Err(error) = replay_certificate(&second, &proof) {
            // @ref LLP 0047.010.000#decision-before-testing — keep the
            // rejection and distinguish it from tool or resource failures.
            let reason = error.to_string();
            if reason
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .contains(
                    "validImage image views clocks tests indexing graph claims = true is false",
                )
                && let Some(note) = g.window_rejection_note()
            {
                return Err(format!("{reason}\n{note}").into());
            }
            return Err(error);
        }
        let elapsed = start.elapsed().as_millis();
        let (link, trial, bound) =
            execute(&second, &candidate, &input, count, steps, unit.as_deref())?;
        if !(peak..=limit).contains(&bound) {
            return Err("invalid exact step bound".into());
        }
        let extended = limit > LIMIT;
        let digest = image_hash(&candidate);
        let cert = blake3_hex(proof.as_bytes());
        let size = candidate.words.len();
        let body_words = body.len();
        detail = if json {
            format!(
                r#","guarded_peak_steps":{peak},"exact_step_bound":{bound},"exact_step_limit":{limit},"termination_only":{extended},"exact_body_words":{body_words},"exact_linked_words":{size},"linked_exact_blake3":"{digest}","credit_proof_blake3":"{cert}","credit_proof_ms":{elapsed},"exact_build_ms":{link},"exact_trial_ms":{trial}"#
            )
        } else {
            format!(
                " Also compared {body_words} unchanged body words ({size} linked). Peak guarded steps {peak}. Maximum static bound {bound} with ceiling {limit}. Above-default termination trial {extended}. Streaming bounds checked in {elapsed} ms. Exact link {link} ms, test {trial} ms."
            )
        };
        if let Some(e) = events {
            let (reads, writes, order, rest) = (e.reads, e.writes, e.order, e.unclaimed);
            detail += &if json {
                format!(
                    r#","event_words":{{"reads":{reads:?},"writes":{writes:?},"store_order":{order:?},"unclaimed":{rest:?}}}"#
                )
            } else {
                format!(
                    " Checked memory events at body words (zero-based). Reads {reads:?}, writes {writes:?}, store order {order:?}, unclaimed {rest:?}."
                )
            };
        }
        if let Some(caller) = caller {
            // @ref LLP 0046.044.005#review-revision — identical admission
            // and invocation transcript, fresh caller storage, no adapter.
            let (same, leaf) = g.direct_caller(caller, limit)?;
            if same != proof[..proposed] || leaf.words != g.call_image().unwrap_or(&body) {
                return Err("direct leaf and frame certificate disagree".into());
            }
            let third = Scratch::new()?;
            let (build, run, charge) =
                execute(&third, &leaf, &input, count, steps, unit.as_deref())?;
            if charge != bound {
                return Err("inconsistent direct bound".into());
            }
            // @ref LLP 0049.002#revision — only after the direct bytes
            // matched at the call site. The digest covers the complete
            // query output including the final newline, not a verdict.
            if json {
                for (field, question) in [
                    ("value_input", g.value_input()),
                    ("caller_value_input", g.caller_value_input(caller)),
                ] {
                    match question {
                        Ok(unit) => {
                            let key = blake3_hex(format!("{unit}\n").as_bytes());
                            detail += &format!(r#","{field}_blake3":"{key}""#);
                        }
                        Err(e) => {
                            detail +=
                                &format!(r#","{field}_blake3":null,"{field}_error":{}"#, jstr(&e));
                        }
                    }
                }
            }
            let hash = image_hash(&leaf);
            let size = leaf.words.len();
            if g.call_image().is_some() {
                let visits = g
                    .procedure_visits()
                    .into_iter()
                    .map(|(pc, n)| format!(r#"{{"bl_word":{pc},"pilot_visits":{n}}}"#))
                    .collect::<Vec<_>>()
                    .join(",");
                detail += &if json {
                    format!(r#","private_calls":[{visits}],"call_refinement_proved":false"#)
                } else {
                    format!(
                        " Private calls [{visits}]. Link control checked. Data and resource refinement unproved."
                    )
                };
            }
            detail += &if json {
                format!(
                    r#","direct_linked_words":{size},"direct_leaf_blake3":"{hash}","direct_build_ms":{build},"direct_trial_ms":{run},"direct_site_checked":true"#
                )
            } else {
                format!(" Also checked a direct register call to {size} linked words.")
            };
        }
    }
    if let (Some(caller), Some(c)) = (caller, &unit) {
        if json {
            detail += &format!(
                r#","caller":{},"region_calls":{calls},"cases_without_calls":{skipped},"caller_c_blake3":"{}""#,
                jstr(caller),
                blake3_hex(c.as_bytes())
            );
        } else {
            detail += &format!(
                " K caller {caller} made {calls} calls. {skipped} cases bypassed the region."
            );
        }
    }
    let n = test.words.len();
    let source = g.report().instructions.len();
    let name = g.name();
    let guards = test.guards;
    let branches = test.branches;
    if json {
        println!(
            r#"{{"target":"darwin-arm64","function":{},"passed":true,"test_only":true,"proved":false,"selectable":false,"cases":{count},"expected_cases":{oracles},"steps":{steps},"source_words":{source},"linked_trial_words":{n},"checked_addresses":{guards},"relocated_branches":{branches},"source_blake3":"{}","region_blake3":"{}","cases_blake3":"{}","linked_trial_blake3":"{}","compiler":{},"preflight_ms":{replay},"build_ms":{build},"trial_ms":{run}{detail}}}"#,
            jstr(name),
            blake3_hex(src.as_bytes()),
            blake3_hex(code.as_bytes()),
            blake3_hex(lines.as_bytes()),
            image_hash(&test),
            jstr(laser_sunfish::COMPILER_SRC_FINGERPRINT)
        );
    } else {
        println!(
            "{name}: Darwin arm64 test only. {count} cases ({oracles} expected), {steps} instructions. {source} source words, {n} linked with adapter and checks, {guards} address checks, {branches} relocated branches. No equivalence proof or native selection.{detail}"
        );
    }
    Ok(())
}

fn image_hash(test: &Trial) -> String {
    blake3_hex(
        &test
            .words
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>(),
    )
}

// @ref LLP 0046.044.007#revision — a partial check is not a
// reusable link. The private inner name covers the actual checked C,
// the selected columns and argument mapping, driver and assembly.
// The same K caller is compiled separately for each calling convention.
fn field_link(test: &Trial, caller: &str) -> Result<String, String> {
    let Some(plan) = &test.field_plan else {
        return Ok(String::new());
    };
    let header = plan.link_header();
    if !caller.starts_with(&header) || !test.driver.contains(&header) {
        return Err("expected the matching checked field caller".into());
    }
    let mut identity = Vec::new();
    for component in [caller, &test.driver, &test.assembly] {
        identity.extend_from_slice(&(component.len() as u64).to_le_bytes());
        identity.extend_from_slice(component.as_bytes());
    }
    Ok(format!(
        "#define LASER_ROW_INNER laser_rows_{}\n",
        blake3_hex(&identity)
    ))
}

fn execute(
    dir: &Scratch,
    test: &Trial,
    input: &Path,
    count: u64,
    steps: u64,
    caller: Option<&str>,
) -> Result<(u128, u128, u64), Box<dyn std::error::Error>> {
    let build = Instant::now();
    fs::write(dir.0.join("trial.s"), &test.assembly)?;
    let header = field_link(test, caller.unwrap_or_default())?;
    fs::write(dir.0.join("trial.c"), format!("{header}{}", test.driver))?;
    let bin = dir.0.join("trial");
    if let Some(c) = caller {
        fs::write(dir.0.join("caller.c"), format!("{header}{c}"))?;
    }
    let mut command = Command::new("clang");
    command
        .current_dir(&dir.0)
        .args(caller.map(|_| "caller.c"))
        .args(caller.map(|_| "-mno-red-zone"))
        .args([
            "-fno-strict-aliasing",
            "-ffp-contract=off",
            "-fno-fast-math",
        ])
        .args([
            "-arch", "arm64", "-std=c11", "-O2", "trial.c", "trial.s", "-o", "trial",
        ]);
    super::bounded_process(
        &mut command,
        &dir.0.join("link"),
        Duration::from_secs(30),
        std::process::Stdio::null(),
    )
    .map_err(|e| format!("test link failed: {e}"))?;
    let build = build.elapsed().as_millis();
    let start = Instant::now();
    let status = with_input(&bin, Duration::from_secs(30), fs::File::open(input)?.into())?;
    let Some(bound) = status
        .strip_prefix(&format!("{count} {steps} "))
        .and_then(|n| n.strip_suffix('\n'))
        .and_then(|n| n.parse::<u64>().ok())
    else {
        return Err(format!("incomplete hardware comparison: {status:?}").into());
    };
    Ok((build, start.elapsed().as_millis(), bound))
}

// @ref LLP 0046.044#check-an-exact-body-at-entry — this is the only
// path from a proposed exact trial to the second test process.
fn replay_certificate(dir: &Scratch, proof: &str) -> Result<(), Box<dyn std::error::Error>> {
    const PIN: &str = include_str!("../../../../../lean/LaserCheck/lean-toolchain");
    let path = dir.0.join("proof.lean");
    fs::write(&path, proof)?;
    let mut cmd = Command::new("lean");
    cmd.current_dir(&dir.0)
        .env("ELAN_TOOLCHAIN", PIN.trim())
        .args(["-j2", "-M", "2048", "-DwarningAsError=true", "--stdin"])
        .stdin(fs::File::open(path)?);
    let report =
        laser_verify::lean_mask::bounded_replay(&mut cmd, &dir.0.join("report"), 65536, 45)
            .map_err(|e| format!("streaming proof failed: {e}"))?;
    let line = report.split_whitespace().collect::<Vec<_>>().join(" ");
    if !axioms(&line) {
        return Err(format!("unexpected streaming proof report: {line}").into());
    }
    Ok(())
}

fn axioms(line: &str) -> bool {
    if line == "'Laser.RegionCredits.checked' does not depend on any axioms" {
        return true;
    }
    let Some(list) = line
        .strip_prefix("'Laser.RegionCredits.checked' depends on axioms: [")
        .and_then(|s| s.strip_suffix(']'))
    else {
        return false;
    };
    let mut used = std::collections::BTreeSet::new();
    list.split(", ")
        .all(|a| matches!(a, "propext" | "Classical.choice" | "Quot.sound") && used.insert(a))
}

#[test]
fn report_is_for_this_proof_and_only_standard_axioms() {
    let good = "'Laser.RegionCredits.checked' depends on axioms: [propext, Quot.sound]";
    assert!(axioms(good));
    for bad in [
        good.replace("checked", "accepted"),
        good.replace("propext", "sorryAx"),
        good.replace("propext", "Quot.sound"),
        good.repeat(2),
    ] {
        assert!(!axioms(&bad))
    }
}
