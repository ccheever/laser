use super::{
    artifacts::Guard, commands_in, dispatch, jobs_with_timings, timings, Command, Dispatch,
    ProcessorClass, Tier,
};
use crate::{
    tree::Inputs,
    units::{Platform, Unit, Units},
    work::Work,
};
use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Instant,
};

mod k {
    include!("trace_bindings.rs");
}

pub(crate) const FILE: &str = "loop/src/hourly/apple-trace.json";
pub(crate) const REFRESH: &str = "scripts/hourly refresh-apple-trace";
mod native {
    include!("trace_store.rs");
}
#[cfg(test)]
mod fixture {
    include!("trace_fixture.rs");
}
#[cfg(test)]
pub(super) use fixture::parse;
#[cfg(test)]
pub(crate) use fixture::Observation;

#[cfg(not(test))]
#[derive(Clone, Debug)]
pub(crate) struct Observation(Vec<u64>, Vec<u8>);
#[derive(Default, Debug)]
struct Table {
    words: Vec<u64>,
    text: Vec<u8>,
    count: u32,
}
fn span(start: usize, len: usize) -> u64 {
    ((u32::try_from(start).unwrap() as u64) << 32) | u32::try_from(len).unwrap() as u64
}
fn put(text: &mut Vec<u8>, s: &str) -> u64 {
    let at = span(text.len(), s.len());
    text.extend_from_slice(s.as_bytes());
    at
}
fn get(text: &[u8], s: u64) -> String {
    let i = (s >> 32) as usize;
    String::from_utf8(text[i..i + s as u32 as usize].to_vec()).unwrap()
}
fn sized(mut buf: Vec<u8>, n: u32) -> String {
    assert!(n as usize <= buf.len());
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
fn space(n: usize) -> usize {
    n.min(u32::MAX as usize)
}

fn decode(s: &[u8]) -> Result<Table, String> {
    let mut text = vec![0; s.len()];
    let mut w = vec![0; space(s.len() + 32)];
    let mut err = vec![0; space(s.len() + 300)];
    let n = k::lo_trace_parse(s, &mut w, &mut text, &mut err).unwrap();
    if n < 0 {
        assert_ne!(n, -1);
        return Err(sized(err, (-n - 2) as u32));
    }
    Ok(Table {
        words: w,
        text,
        count: n as u32,
    })
}

impl Table {
    fn project(self, text: &mut Vec<u8>, current: bool) -> Vec<u64> {
        let origin = u32::try_from(text.len()).unwrap();
        let mut dst = vec![0; 4 * self.count as usize];
        let mut scratch = vec![0; space(128 + self.text.len() * 6 + self.words.len() * 3)];
        text.extend(self.text);
        assert!(k::lo_trace_project(
            &self.words,
            text,
            self.count,
            origin,
            current,
            &mut dst,
            &mut scratch
        )
        .unwrap());
        dst
    }
}

fn message(kind: u32, id: &str) -> String {
    let mut dst = vec![0; space(id.len() * 5 + 128)];
    let n = k::lo_trace_message(kind, id.as_bytes(), &mut dst).unwrap();
    sized(dst, n)
}
pub(super) fn refresh_command(id: &str) -> String {
    message(0, id)
}
pub(super) fn orphan(id: &str) -> String {
    message(1, id)
}
pub(super) fn stale(id: &str) -> String {
    message(2, id)
}

fn macos_hourly_units(units: &Units) -> impl Iterator<Item = &Unit> {
    let mut text = vec![];
    let mut words = vec![units.units.len() as u64, 0, 0, 0, 0];
    for u in &units.units {
        // The shared catalog projection needs only id, gate and platform
        // for this query. Unused lists are empty and options are absent.
        let mut row = [0; 28];
        row[0] = put(&mut text, &u.id);
        row[1] = u64::MAX;
        row[3..12].fill(u64::MAX);
        row[16] = u64::MAX;
        row[26] = 1 + u.gate() as u64;
        row[27] = u.platform.map_or(u32::MAX as u64, |p| p as u64);
        words.extend(row);
    }
    let mut ids = vec![0; units.units.len()];
    let n = k::lo_trace_members(&words, &text, &mut ids).unwrap();
    assert_ne!(n, u32::MAX);
    ids.into_iter()
        .take(n as usize)
        .map(|i| &units.units[i as usize])
}
fn identity(u: &Unit) -> (String, Option<&str>) {
    let prep = u.prepare.as_deref().unwrap_or("");
    let mut cmd = vec![0; space(prep.len() + u.check.len() + 32)];
    let mut opt = [0];
    let n = k::lo_trace_identities(
        u.check.as_bytes(),
        prep.as_bytes(),
        u.prepare.is_some(),
        u.build_prepare.is_some(),
        u.tool_build.is_some(),
        &mut cmd,
        &mut opt,
    )
    .unwrap();
    (
        sized(cmd, n),
        [None, u.build_prepare.as_deref(), u.tool_build.as_deref()][opt[0] as usize],
    )
}
#[cfg(test)]
pub(super) struct Identities<'a> {
    ids: Vec<u64>,
    text: Vec<u8>,
    payload: Vec<(String, Option<&'a str>)>,
}
#[cfg(test)]
impl<'a> Identities<'a> {
    pub(super) fn get(&self, id: &str) -> Option<&(String, Option<&'a str>)> {
        let i = k::lo_trace_lookup(&self.text, &self.ids, id.as_bytes()).unwrap();
        self.payload.get(i as usize)
    }
}
#[cfg(test)]
pub(super) fn macos_identities(units: &Units) -> Identities<'_> {
    let mut m = Identities {
        ids: vec![],
        text: vec![],
        payload: vec![],
    };
    for u in macos_hourly_units(units) {
        m.ids.push(put(&mut m.text, &u.id));
        m.payload.push(identity(u));
    }
    m
}

fn step(
    operation: u32,
    input: &[u8],
    mut host: impl FnMut(u64) -> Result<(u64, u64), String>,
) -> Result<(), String> {
    let mut state = [0; 20];
    let mut buf = [0; 128];
    let mut error = None;
    let mut op = k::lo_trace_step(0, operation, input, &mut state, &mut buf, &[]).unwrap();
    while op != 0 {
        assert_ne!(op, u32::MAX);
        let (value, failed, n) = match host(state[4]) {
            Ok((v, n)) => (v, 0, n),
            Err(e) => {
                error.get_or_insert(e);
                (0, 1, 0)
            }
        };
        let reply = [state[1], value, failed, state[2], state[3], n];
        op = k::lo_trace_step(1, operation, input, &mut state, &mut buf, &reply).unwrap();
    }
    if state[11] != 0 {
        return Err(error.unwrap_or_else(|| sized(buf.to_vec(), state[12] as u32)));
    }
    Ok(())
}

pub(super) fn coverage(
    root: &Path,
    units: &Units,
    include: impl Fn(&Unit) -> bool,
) -> Result<(Vec<String>, usize), String> {
    let mut rows = Table::default();
    step(2, &[], |_| {
        if let Some(s) = crate::units::read(root, FILE)? {
            rows = decode(s.as_bytes())?;
        }
        Ok((0, 0))
    })?;
    let mut text = vec![];
    let mut resources = vec![];
    let mut catalog = vec![];
    let list: Vec<_> = macos_hourly_units(units).collect();
    for u in &list {
        catalog.extend([
            put(&mut text, &u.id),
            span(resources.len(), u.exclusive.len()),
            include(u) as u64,
        ]);
        resources.extend(u.exclusive.iter().map(|s| put(&mut text, s)));
    }
    let w = rows.project(&mut text, false);
    let ids: Vec<_> = w.chunks_exact(4).map(|r| r[0]).collect();
    let flags: Vec<_> = w.chunks_exact(4).map(|r| r[3] as u8).collect();
    let mut result = vec![0; list.len() + 2];
    assert!(k::lo_trace_coverage(&text, &catalog, &resources, &ids, &flags, &mut result).unwrap());
    Ok((
        result[2..2 + result[0] as usize]
            .iter()
            .map(|&i| list[i as usize].id.clone())
            .collect(),
        result[1] as usize,
    ))
}

pub(crate) fn refusals(
    units: &Units,
    inputs: &Inputs,
    changed: &[String],
    previous: impl FnOnce() -> Result<String, String>,
    work: &Work,
) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    let changed: Vec<_> = changed.iter().map(|s| put(&mut paths, s)).collect();
    let mut plan = [0; 3];
    let first = k::lo_trace_audit_read(0, &changed, &paths, false, true, 0, &mut plan).unwrap();
    if first == 0 {
        return Ok(vec![]);
    }
    assert_eq!(first, 1);
    let mut read = |event, bytes: Option<Result<&[u8], String>>| {
        let present = matches!(bytes, Some(Ok(_)));
        let parsed = bytes
            .map(|s| s.and_then(decode))
            .transpose()
            .map(Option::unwrap_or_default);
        let count = parsed.as_ref().map_or(0, |r| r.count);
        let action =
            k::lo_trace_audit_read(event, &[], &[], present, parsed.is_ok(), count, &mut plan)
                .unwrap();
        work.add(|c| {
            c.apple_trace_files += plan[1];
            c.apple_trace_rows += plan[2];
        });
        (action, parsed)
    };
    let (action, parsed) = read(1, inputs.get(FILE).map(|i| i.bytes()));
    match action {
        0 => return Ok(vec![]),
        3 => return Ok(vec![parsed.unwrap_err()]),
        2 | 4 => {}
        _ => unreachable!(),
    }
    let rows = parsed?;
    let mut base = Table::default();
    let mut error = String::new();
    if action == 2 {
        let old = previous()?;
        let (done, parsed) = read(2, (!old.is_empty()).then_some(Ok(old.as_bytes())));
        assert_eq!(done, 4);
        match parsed {
            Ok(r) => base = r,
            Err(e) => error = e,
        }
    }
    let mut text = vec![];
    let mut w = vec![];
    for u in macos_hourly_units(units) {
        let (command, prep) = identity(u);
        w.extend([
            put(&mut text, &u.id),
            put(&mut text, &command),
            prep.map_or(u64::MAX, |s| put(&mut text, s)),
            0,
        ]);
    }
    let count = w.len() / 4;
    let current = rows.count;
    let mut result = vec![0; current as usize + base.count as usize + 3];
    w.extend(rows.project(&mut text, true));
    w.extend(base.project(&mut text, false));
    let mut dst = vec![0; space(256 * result.len() + text.len() * 6 + error.len())];
    #[cfg(test)]
    let scan = work.seed_apple_trace_scans;
    #[cfg(not(test))]
    let scan = false;
    loop {
        if k::lo_trace_refusals(
            &w,
            &text,
            count as u32,
            current,
            error.as_bytes(),
            scan,
            &mut result,
            &mut dst,
        )
        .unwrap()
        {
            break;
        }
        let n = space(dst.len() * 2);
        assert!(n > dst.len());
        dst.resize(n, 0);
    }
    work.add(|c| c.apple_trace_rename_visits += result[1]);
    Ok(result[2..2 + result[0] as usize]
        .iter()
        .map(|&s| get(&dst, s))
        .collect())
}

pub(super) fn request(
    units: &Units,
    commands: &mut [Command],
    ids: &[String],
) -> Result<Vec<usize>, String> {
    let mut text = vec![];
    let args: Vec<_> = ids.iter().map(|s| put(&mut text, s)).collect();
    let mac: Vec<_> = macos_hourly_units(units)
        .map(|u| put(&mut text, &u.id))
        .collect();
    let mut names = vec![];
    let mut spans = vec![];
    let mut marks = vec![];
    for cmd in commands.iter() {
        spans.push(span(names.len(), cmd.units.len()));
        names.extend(cmd.units.iter().map(|s| put(&mut text, s)));
        marks.push(cmd.apple_trace_request.is_some() as u8);
    }
    let mut indices = vec![0; ids.len() + 1];
    let mut err = vec![0; space(text.len() + 80)];
    let n = k::lo_trace_request(
        &text,
        &args,
        &mac,
        &names,
        &spans,
        &marks,
        &mut indices,
        &mut err,
    )
    .unwrap();
    let mut requested = vec![];
    for (id, &index) in ids.iter().zip(&indices[1..1 + indices[0] as usize]) {
        commands[index as usize].apple_trace_request = Some(id.clone());
        requested.push(index as usize);
    }
    if n != 0 {
        return Err(sized(err, n));
    }
    Ok(requested)
}
