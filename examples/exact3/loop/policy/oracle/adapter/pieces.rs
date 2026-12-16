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
            n = (2 * n).min(u32::MAX as usize);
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
    let data = table(2, "", s)?;
    let mut fields = data.split(|b| *b == 0);
    let mut result = BTreeMap::new();
    while let (Some(name), Some(count)) = (fields.next(), fields.next()) {
        let mut bytes = Vec::new();
        let mut it = name.iter().copied();
        while let Some(x) = it.next() {
            bytes.push(if x == 2 { it.next().unwrap() - 48 } else { x });
        }
        result.insert(
            String::from_utf8(bytes).unwrap(),
            std::str::from_utf8(count).unwrap().parse().unwrap(),
        );
    }
    Ok(result)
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
    for (name, input) in inputs {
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
    prefetch(
        inputs
            .values()
            .zip(&selected)
            .filter(|(_, i)| **i != u32::MAX)
            .map(|(input, _)| input),
    )?;
    let list: Vec<_> = inputs.values().collect();
    for (i, (&target, file)) in selected.iter().zip(inputs.keys()).enumerate() {
        if target == u32::MAX {
            continue;
        }
        let Some(input) = list.get(target as usize) else {
            break;
        };
        let observation = &mut files[i * 4 + 2..i * 4 + 4];
        let value = input.bytes();
        if let Err(message) = &value {
            observation[0] = pack(&mut data, message.as_bytes());
        }
        entered("observe");
        if !k::lo_policy_observe(
            file.as_bytes(),
            value.as_ref().copied().unwrap_or_default(),
            value.is_err(),
            observation,
        )
        .unwrap()
        {
            break;
        }
    }
    run(false, &data, &files, &mut selected).map(drop)
}

#[cfg(test)]
mod tests;
