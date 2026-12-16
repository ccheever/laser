//! Lend the command catalog, filesystem and process handles to the K job.
use crate::gate::{build_command, prepare_part_only_builds};
use crate::process::{command_output, shell, Output};
use crate::units::{Unit, Units};
use serde_json::Value;
use std::{
    collections::HashMap,
    path::Path,
    time::{Duration, Instant},
};
#[path = "cli.rs"]
mod k;
include!("loans.rs");

pub(crate) fn reading(
    targets: &crate::hourly::artifacts::Targets,
    unit: &Unit,
    mut execute: impl FnMut(&str, bool, bool) -> Result<Output, String>,
) -> Result<Output, String> {
    let build = build_command(&unit.check);
    let mut checks = None;
    let mut builds = false;
    if let Some(p) = &unit.prepare {
        let mut at = 0;
        loop {
            let end = k::lo_cli_part(p.as_bytes(), at).unwrap();
            let part = &p[at as usize..end as usize];
            builds = build_command(part).is_some() || prepare_part_only_builds(part);
            if builds || end as usize == p.len() {
                break;
            }
            at = end + 4;
        }
    }
    if unit.gate() && build.as_ref() != Some(&unit.check) {
        checks = crate::hourly::artifacts::chained_bun_steps(&unit.check);
    }
    let mut state = [0; 5];
    let mut last: Option<Output> = None;
    loop {
        let op = k::lo_cli_reading(
            unit.prepare.is_some(),
            builds,
            build.is_some(),
            build.as_ref() == Some(&unit.check),
            unit.gate(),
            unit.max_format_files.is_some(),
            cfg!(cli_checked),
            checks.as_ref().map_or(1, |v| v.len() as u32),
            last.as_ref().is_some_and(|o| o.success),
            last.as_ref().map_or(0, |o| o.elapsed_ms),
            last.as_ref().map_or(0, |o| o.cpu_ms),
            &mut state,
        )
        .unwrap();
        let step = match op {
            1 => unit.prepare.as_ref().unwrap(),
            2 => build.as_ref().unwrap(),
            3 => checks
                .as_ref()
                .map_or(&unit.check, |v| &v[state[1] as usize - 1]),
            4 => {
                let mut output = last.unwrap();
                output.elapsed_ms = state[2];
                output.cpu_ms = state[3];
                if state[4] & 8 != 0 {
                    format_drift(&mut output, unit.max_format_files.unwrap());
                }
                return Ok(output);
            }
            _ => panic!("invalid reading or accounting overflow"),
        };
        let mut o = command_output(execute(step, state[4] & 1 != 0, state[4] & 2 != 0))?;
        crate::hourly::artifacts::refuse_empty_tests(step, &mut o, state[4] & 4 != 0, targets);
        last = Some(o);
    }
}

pub(crate) fn format_drift(output: &mut Output, ceiling: usize) {
    let mut dst = [0; 160];
    let mut files = vec![0; output.log.len() / 10 + 1];
    let word = k::lo_cli_drift(
        output.log.as_bytes(),
        output.success,
        output.timed_out,
        output.code == Some(1),
        ceiling as u64,
        &mut files,
        &mut dst,
    )
    .unwrap();
    output.success = word >> 32 == 1;
    output
        .log
        .push_str(std::str::from_utf8(&dst[..word as u32 as usize]).unwrap());
}

fn problem(code: u32, id: &str, log: &str) -> String {
    render(|dst| k::lo_cli_problem(code, id.as_bytes(), log.as_bytes(), dst).unwrap())
}

fn project(ids: &[String], check: bool, units: &[Unit]) -> Vec<u8> {
    let mut data = vec![
        (check as u64) + 2 * u64::from(cfg!(cli_checked)),
        ids.len() as u64,
        units.len() as u64,
    ];
    let mut text = String::new();
    let base = 8 * (3 + ids.len() + 5 * units.len());
    for id in ids {
        data.push(span(&mut text, base, id));
    }
    for u in units {
        for s in [
            Some(&u.id),
            u.prepare.as_ref(),
            Some(&u.check),
            u.source.as_ref(),
        ] {
            data.push(s.map_or(u64::MAX, |s| span(&mut text, base, s)));
        }
        data.push(u.gate() as u64);
    }
    let mut input: Vec<u8> = data.into_iter().flat_map(u64::to_le_bytes).collect();
    input.extend(text.as_bytes());
    input
}

fn edit(raw: &str, file: &str, id: &str, state: &[u64]) -> Result<String, String> {
    let mut events = vec![0u32; 256];
    let mut text = vec![0; raw.len()];
    let mut dst = vec![0; raw.len()];
    loop {
        let n = k::lo_cli_document(
            raw.as_bytes(),
            file.as_bytes(),
            id.as_bytes(),
            &state[21..28],
            &mut events,
            &mut text,
            &mut dst,
        )
        .unwrap();
        if n == u64::MAX {
            return Err(problem(21, id, ""));
        }
        if n == u64::MAX - 1 {
            let capacity = (events.len() * 2).min(u32::MAX as usize);
            assert!(capacity > events.len());
            events.resize(capacity, 0);
        } else if n > dst.len() as u64 {
            dst.resize(n as usize, 0);
        } else {
            dst.truncate(n as usize);
            return Ok(String::from_utf8(dst).unwrap());
        }
    }
}

fn report(selection: bool, option: u64, rows: Vec<String>, errors: Vec<String>) -> Value {
    let mut text = String::new();
    let r: Vec<_> = rows.iter().map(|s| span(&mut text, 0, s)).collect();
    let e: Vec<_> = errors.iter().map(|s| span(&mut text, 0, s)).collect();
    let bytes =
        render(|dst| k::lo_cli_report(selection, option, text.as_bytes(), &r, &e, dst).unwrap());
    serde_json::from_str(&bytes).unwrap()
}

pub fn measure(root: &Path, ids: &[String], check: bool) -> Result<Value, String> {
    if ids.is_empty() {
        return Err(problem(16, "", ""));
    }
    let units = Units::load_measuring(root)?;
    let input = project(ids, check, &units.units);
    let mut state = vec![0; 36 + ids.len() + units.units.len()];
    let mut files = HashMap::new();
    let (mut loads, mut failures, mut measurements) = (Vec::new(), Vec::new(), Vec::new());
    let mut reply = Vec::new();
    let mut error = None;
    loop {
        let op = k::lo_cli_step(
            u32::from(!reply.is_empty()),
            2,
            &input,
            &mut state,
            &mut [],
            &reply,
        )
        .unwrap();
        if op == 0 {
            if let Some(reason) = error {
                return Err(reason);
            }
            if state[15] == 19 {
                panic!("budget overflow");
            }
            if state[11] != 0 {
                let id = std::str::from_utf8(
                    &input[(state[34] >> 32) as usize..][..state[34] as u32 as usize],
                )
                .unwrap();
                return Err(problem(state[15] as u32, id, ""));
            }
            return Ok(report(false, check as u64, measurements, failures));
        }
        reply = completion(&state);
        let result = (|| -> Result<(), String> {
            match state[4] {
                20 => {
                    crate::gate::deps_files(
                        &units.build,
                        crate::BUILD_FILES,
                        Instant::now() + Duration::from_secs(state[5]),
                    )?;
                }
                21 => {
                    if state[20] == 0 {
                        loads.clear();
                    }
                    loads.push(
                        crate::process::capture(root, &["uptime"], &[], None)?
                            .trim()
                            .to_string(),
                    );
                }
                22 => {
                    let reader = &units.units[state[19] as usize];
                    let deadline = Instant::now() + Duration::from_secs(state[5]);
                    let o = reading(&units.targets, reader, |step, _, _| {
                        if reader.gate() {
                            units
                                .environment
                                .as_ref()
                                .unwrap()
                                .shell(root, step, deadline)
                        } else {
                            shell(root, step, deadline)
                        }
                    })?;
                    reply[1] = o.cpu_ms;
                    reply[5] = o.success as u64;
                    if !o.success {
                        failures.push(problem(22, &units.units[state[18] as usize].id, &o.log));
                    }
                }
                23 | 24 => {
                    let row = &units.units[state[30] as usize];
                    if state[4] == 24 {
                        let file = row.source.as_ref().unwrap();
                        let raw =
                            std::fs::read_to_string(root.join(file)).map_err(|e| e.to_string())?;
                        let doc = files.entry(file).or_insert(raw);
                        *doc = edit(doc, file, &row.id, &state)?;
                    }
                    let mut text = String::new();
                    let mut w = vec![span(&mut text, 0, &row.id)];
                    w.extend(loads.iter().map(|s| span(&mut text, 0, s)));
                    w.extend(&state[21..28]);
                    measurements.push(render(|dst| {
                        k::lo_cli_measurement(text.as_bytes(), &w, dst).unwrap()
                    }));
                }
                25 => {
                    let file = units.units[state[30] as usize].source.as_ref().unwrap();
                    let raw = files[file].to_string();
                    std::fs::write(root.join(file), &raw).map_err(|e| e.to_string())?;
                    reply[5] = raw.len() as u64;
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e) = result {
            error = Some(e);
            reply[2] = 1;
        }
    }
}

pub fn selections(root: &Path, margin: Option<u64>) -> Result<Value, String> {
    selection_report(&mut Units::load(root, None)?, margin)
}

pub(crate) fn selection_report(units: &mut Units, margin: Option<u64>) -> Result<Value, String> {
    let input: Vec<u8> = [
        margin.is_some() as u64,
        margin.unwrap_or_default(),
        units.selection_margin_ms,
    ]
    .into_iter()
    .flat_map(u64::to_le_bytes)
    .collect();
    let mut state = [0; 17];
    if k::lo_cli_step(0, 3, &input, &mut state, &mut [], &[]).unwrap() == 0 {
        return Err(problem(state[15] as u32, "", ""));
    }
    units.selection_margin_ms = state[16];
    let mut rows = Vec::new();
    let (_, failures) = units.budget_report_for(Some(&mut rows));
    let mut text = String::new();
    let mut words = Vec::new();
    for (path, ms, _) in &rows {
        words.extend([span(&mut text, 0, path), *ms]);
    }
    let mut indices = vec![0; rows.len()];
    assert!(k::lo_cli_sort(text.as_bytes(), &words, &mut indices).unwrap());
    let selections: Vec<_> = indices
        .into_iter()
        .map(|i| {
            let (path, ms, ids) = &rows[i as usize];
            let mut data = String::new();
            let mut w = vec![span(&mut data, 0, path), *ms];
            for &j in ids {
                let u = &units.units[j];
                w.extend([
                    span(&mut data, 0, &u.id),
                    span(&mut data, 0, &u.check),
                    u.measured_ms.is_some() as u64,
                    u.measured_ms.unwrap_or_default(),
                ]);
            }
            render(|dst| k::lo_cli_selection(data.as_bytes(), &w, dst).unwrap())
        })
        .collect();
    let reply = completion(&state);
    assert_eq!(
        k::lo_cli_step(1, 3, &input, &mut state, &mut [], &reply).unwrap(),
        0
    );
    Ok(report(true, state[16], selections, failures))
}
