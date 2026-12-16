use crate::tree::{prefetch, Inputs};
use std::collections::BTreeMap;

pub(crate) mod k {
    include!(concat!(env!("POLICY_BUILD"), "/abi/policy.rs"));
}

pub(crate) fn entered(key: &str) {
    if std::env::var("LO_POLICY_DISABLE").as_deref() == Ok(key) {
        panic!("policy entry disabled {key}");
    }
    if let Ok(path) = std::env::var("LO_POLICY_TRACE") {
        use std::io::Write;
        let line = format!("{} {key}\n", std::thread::current().name().unwrap_or("-"));
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
    }
}

pub(crate) fn pack(data: &mut Vec<u8>, v: &[u8]) -> u64 {
    let pos = u32::try_from(data.len()).unwrap();
    data.extend(v);
    u32::try_from(data.len()).unwrap();
    (u64::from(pos) << 32) | v.len() as u64
}

pub(crate) fn loans(
    mut call: impl FnMut(&mut [u64], &mut [u8], &mut [u32], &mut [u8], &mut [u8]) -> u64,
) -> Result<Vec<u8>, String> {
    let mut n = 1024usize;
    loop {
        let mut dst = vec![0; n];
        let result = call(
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut dst,
        );
        if result == u64::MAX {
            assert!(n < u32::MAX as usize);
            n = n.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        dst.truncate(result as u32 as usize);
        return if result >> 32 == 0 {
            Ok(dst)
        } else {
            Err(String::from_utf8(dst).unwrap())
        };
    }
}

fn table(op: u32, before: &str, after: &str) -> Result<Vec<u8>, String> {
    loans(|t, b, e, r, d| {
        k::pt_run(
            op,
            before.as_bytes(),
            after.as_bytes(),
            b"",
            b"",
            b"",
            t,
            b,
            e,
            r,
            d,
        )
        .unwrap()
    })
}

pub fn validate(s: &str) -> Result<(), String> {
    entered("validate");
    table(1, "", s).map(drop)
}

pub fn transition(before: &str, after: &str) -> Result<(), String> {
    entered("public");
    table(3, before, after).map(drop)
}

pub fn ceilings(s: &str) -> Result<BTreeMap<String, usize>, String> {
    entered("ceilings");
    let mut n = 1024usize;
    loop {
        let mut pool = vec![0; n];
        let mut pairs = vec![0; n];
        let mut dst = vec![0; n];
        let result = k::lo_policy_ceilings(
            s.as_bytes(),
            &mut vec![0; n],
            &mut pool,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut pairs,
            &mut dst,
        )
        .unwrap();
        if result == u64::MAX {
            assert!(n < u32::MAX as usize);
            n = n.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        if result >> 32 != 0 {
            dst.truncate(result as u32 as usize);
            return Err(String::from_utf8(dst).unwrap());
        }
        return Ok(pairs
            .chunks_exact(2)
            .take(result as usize)
            .map(|p| {
                let start = (p[0] >> 32) as usize;
                let name = &pool[start..start + p[0] as u32 as usize];
                (String::from_utf8(name.to_vec()).unwrap(), p[1] as usize)
            })
            .collect());
    }
}

pub(crate) fn replay_bounds(file: &str, s: &str) -> Result<[usize; 3], String> {
    entered("bounds");
    let mut limits = [0; 3];
    loans(|t, b, e, r, d| {
        k::lo_policy_bounds(file.as_bytes(), s.as_bytes(), t, b, e, r, &mut limits, d).unwrap()
    })?;
    Ok(limits.map(|x| usize::try_from(x).unwrap()))
}

#[cfg(test)]
pub(crate) fn check_transition(
    before: &str,
    after: &str,
    message: &str,
    inputs: &Inputs,
) -> Result<(), String> {
    check_transition_with_changed(before, after, message, inputs, &[])
}

pub(crate) fn check_transition_with_changed(
    before: &str,
    after: &str,
    message: &str,
    inputs: &Inputs,
    changed: &[String],
) -> Result<(), String> {
    entered("revision");
    let mut data = Vec::new();
    let mut files = Vec::new();
    let mut handles = Vec::with_capacity(inputs.len());
    for (name, input) in inputs {
        handles.push(input);
        files.extend([
            pack(&mut data, name.as_bytes()),
            input
                .link
                .as_ref()
                .map_or(u64::MAX, |(_, s)| pack(&mut data, s.as_bytes())),
            0,
            0,
        ]);
    }
    let changes: Vec<_> = changed
        .iter()
        .map(|s| pack(&mut data, s.as_bytes()))
        .collect();
    let mut selected = vec![0; inputs.len()];
    let run = |plan: bool, data: &[u8], files: &[u64], sel: &mut [u32]| {
        loans(|t, b, e, r, d| {
            k::lo_policy_transition(
                plan,
                before.as_bytes(),
                after.as_bytes(),
                message.as_bytes(),
                data,
                files,
                &changes,
                sel,
                t,
                b,
                e,
                r,
                d,
            )
            .unwrap()
        })
    };
    run(true, &data, &files, &mut selected)?;
    let mut batch = vec![0; inputs.len()];
    let count = k::lo_policy_batch(&selected, &mut batch).unwrap();
    let batch = &batch[..count as usize];
    prefetch(batch.iter().map(|&i| handles[i as usize]))?;
    let mut state = [0; 7];
    let mut target =
        k::lo_policy_read(0, 0, &[], &data, &selected, batch, &mut files, &mut state).unwrap();
    let mut borrowed = None;
    while target != u32::MAX {
        entered("observe");
        let (action, error, chunk) = match handles[target as usize].bytes() {
            Err(message) => {
                borrowed = Some(message);
                (2, 1, &[][..])
            }
            Ok(bytes) => {
                let rest = &bytes[state[1] as usize..];
                let end = rest.len().min(u32::MAX as usize);
                (if end == rest.len() { 1 } else { 3 }, 0, &rest[..end])
            }
        };
        target = k::lo_policy_read(
            action, error, chunk, &data, &selected, batch, &mut files, &mut state,
        )
        .unwrap();
    }
    if k::lo_policy_borrowed_error(&files, &state, batch).unwrap() == 1 {
        return Err(borrowed.unwrap());
    }
    run(false, &data, &files, &mut selected).map(drop)
}

#[cfg(test)]
mod tests;
