//! Lend the command catalog, filesystem and process handles to the K job.
use crate::gate::{build_command, prepare_part_only_builds};
use crate::process::{command_output, shell, Output};
use crate::units::{Unit, Units};
use serde_json::Value;
use std::{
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

fn project(ids: &[String], check: bool, units: &Units) -> Vec<u8> {
    let (catalog, mut text, _) = units.cli_catalog();
    let requested: Vec<_> = ids
        .iter()
        .map(|id| {
            let start = u32::try_from(text.len()).unwrap();
            text.extend_from_slice(id.as_bytes());
            (u64::from(start) << 32) | u64::from(u32::try_from(id.len()).unwrap())
        })
        .collect();
    let flags = u64::from(check) | (u64::from(cfg!(cli_checked)) << 1);
    let mut words = vec![0; 3 + ids.len() + 5 * units.units.len()];
    let count = k::lo_cli_project(&catalog, &text, &requested, flags, &mut words).unwrap();
    assert_eq!(count, words.len() as u64);
    let mut input: Vec<_> = words.into_iter().flat_map(u64::to_le_bytes).collect();
    input.extend(text);
    input
}

fn grow<T: Default + Clone>(loan: &mut Vec<T>, requested: u64) {
    if requested > loan.len() as u64 {
        loan.resize(
            u32::try_from(requested).expect("K loan size") as usize,
            T::default(),
        );
    }
}

pub fn measure(root: &Path, ids: &[String], check: bool) -> Result<Value, String> {
    if ids.is_empty() {
        return Err(problem(16, "", ""));
    }
    let units = Units::load_measuring(root)?;
    let input = project(ids, check, &units);
    let mut state = vec![0; 36 + ids.len() + units.units.len()];
    // Loans grow to sizes requested by K. The host retains no file map,
    // load strings, published measurement list or failure list.
    let mut index = vec![0u64; 7];
    let mut pending = vec![];
    let mut events = vec![0; 256];
    let mut decoded = vec![];
    let mut draft = vec![];
    let mut book = vec![0u64; 11];
    let mut data = vec![];
    let mut dst = vec![];
    let mut collect = |state: &[u64], raw: &[u8], success: bool| loop {
        match k::lo_cli_batch(&input, state, raw, success, &mut book, &mut data, &mut dst).unwrap()
        {
            0 => {
                break (state[0] == 0)
                    .then(|| serde_json::from_slice(&dst[..book[9] as usize]).unwrap())
            }
            3 => {
                grow(&mut data, book[8]);
                grow(&mut dst, book[9]);
                let words = book[10];
                grow(&mut book, words);
            }
            _ => panic!("invalid measurement projection"),
        }
    };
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
            return Ok(collect(&state, &[], true).unwrap());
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
                    let raw = crate::process::capture(root, &["uptime"], &[], None)?;
                    collect(&state, raw.as_bytes(), true);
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
                    collect(&state, o.log.as_bytes(), o.success);
                }
                23..=25 => {
                    if state[4] != 23 {
                        let row = &units.units[state[30] as usize];
                        let path = root.join(row.source.as_deref().unwrap());
                        let raw = if state[4] == 24 {
                            std::fs::read_to_string(&path).map_err(|e| e.to_string())?
                        } else {
                            String::new()
                        };
                        loop {
                            match k::lo_cli_pending(
                                &input,
                                &state,
                                raw.as_bytes(),
                                &mut index,
                                &mut pending,
                                &mut events,
                                &mut decoded,
                                &mut draft,
                            )
                            .unwrap()
                            {
                                0 => break,
                                3 => {
                                    grow(&mut draft, index[2]);
                                    grow(&mut decoded, index[3]);
                                    grow(&mut events, index[4]);
                                    grow(&mut pending, index[5]);
                                    let words = index[6];
                                    grow(&mut index, words);
                                }
                                21 => return Err(problem(21, &row.id, "")),
                                _ => panic!("invalid draft projection"),
                            }
                        }
                        if state[4] == 25 {
                            let span = index[1];
                            let bytes = &pending[(span >> 32) as usize..][..span as u32 as usize];
                            std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
                            reply[5] = bytes.len() as u64;
                            return Ok(());
                        }
                    }
                    collect(&state, &[], true);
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
    let mut bounds = vec![0u32];
    for (path, ms, ids) in &rows {
        words.extend([span(&mut text, 0, path), *ms]);
        for &j in ids {
            let unit = &units.units[j];
            words.extend([
                span(&mut text, 0, &unit.id),
                span(&mut text, 0, &unit.check),
                unit.measured_ms.is_some() as u64,
                unit.measured_ms.unwrap_or_default(),
            ]);
        }
        bounds.push(u32::try_from(words.len()).unwrap());
    }
    let errors: Vec<_> = failures.iter().map(|s| span(&mut text, 0, s)).collect();
    let mut keys = vec![0; rows.len() * 2];
    let mut indices = vec![0; rows.len()];
    let mut spans = vec![0; rows.len()];
    let mut scratch = vec![];
    let bytes = render(|dst| loop {
        let n = k::lo_cli_selections(
            state[16],
            text.as_bytes(),
            &words,
            &bounds,
            &errors,
            &mut keys,
            &mut indices,
            &mut spans,
            &mut scratch,
            dst,
        )
        .unwrap();
        assert_ne!(n, u64::MAX);
        if n >> 32 == 0 {
            break n as u32;
        }
        grow(&mut scratch, n >> 32);
    });
    let reply = completion(&state);
    assert_eq!(
        k::lo_cli_step(1, 3, &input, &mut state, &mut [], &reply).unwrap(),
        0
    );
    Ok(serde_json::from_str(&bytes).unwrap())
}
