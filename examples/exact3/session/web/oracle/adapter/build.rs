use crate::k;
use exact_session_host::{BuildInput, BuildRecord, BuildStatus, BuildStep};

pub(super) fn key(v: &serde_json::Value) -> Result<String, String> {
    let mut buf = [0; 96];
    // A wider host string can lend a maximum-length ABI slice. K rejects
    // that length before reading any bytes, just as it rejects the full key.
    let bytes = v.as_str().unwrap_or_default().as_bytes();
    let bytes = &bytes[..bytes.len().min(u32::MAX as usize)];
    let n = k::sw_receipt(bytes, &mut buf).unwrap();
    assert_ne!(n, 0);
    let text = String::from_utf8(buf[..n.unsigned_abs() as usize].to_vec()).unwrap();
    if n > 0 {
        Ok(text)
    } else {
        Err(text)
    }
}

pub(super) fn changed(file: &str, before: &str, after: &str) -> Option<BuildInput> {
    changed_with_limit(file, before, after, 1 << 20)
}

fn changed_with_limit(file: &str, before: &str, after: &str, limit: u32) -> Option<BuildInput> {
    let mut span = [0; 4];
    let mut state = k::SwChange::default();
    let mut op = if before.len().max(after.len()) <= limit as usize {
        k::sw_changed(before.as_bytes(), after.as_bytes(), &mut span).unwrap()
    } else {
        k::sw_change_begin(
            &mut state,
            before.len() as u64,
            after.len() as u64,
            limit,
            &mut span,
        )
        .unwrap()
    };
    while op == 3 || op == 4 {
        let n = state.width as usize;
        let a = &before.as_bytes()[state.a as usize..][..n];
        let b = if op == 3 {
            &after.as_bytes()[state.b as usize..][..n]
        } else {
            &[]
        };
        op = k::sw_change_feed(&mut state, a, b, &mut span).unwrap();
    }
    match op {
        0 => None,
        1 => Some(BuildInput {
            file: file.into(),
            range: Some(span),
        }),
        _ => unreachable!(),
    }
}

fn project(
    record: &mut BuildRecord,
    op: u32,
    fresh: &str,
    mut input: Option<BuildInput>,
    reopened: bool,
) {
    let mut bytes = vec![0; record.key.len() + record.key.len().max(fresh.len())];
    let mut words = [0; 11];
    assert_eq!(
        k::sw_build(
            op,
            record.key.as_bytes(),
            fresh.as_bytes(),
            input.is_some() as u32,
            reopened,
            &mut bytes,
            &mut words
        )
        .unwrap(),
        1
    );
    let (key, previous) = bytes.split_at(words[0] as usize);
    let previous = &previous[..record.key.len()];
    record.previous_key = (words[1] != 0).then(|| String::from_utf8(previous.to_vec()).unwrap());
    record.key = String::from_utf8(key.to_vec()).unwrap();
    record.steps = words[3..]
        .chunks_exact(4)
        .take(words[2] as usize)
        .map(|step| {
            let mut name = [0; 16];
            let n = k::sw_name(step[0], &mut name).unwrap();
            BuildStep {
                name: String::from_utf8(name[..n as usize].to_vec()).unwrap(),
                status: [BuildStatus::Rebuilt, BuildStatus::Reused][step[1] as usize],
                inputs: match step[2] {
                    0 => vec![],
                    1 => vec![input.take().unwrap()],
                    _ => unreachable!(),
                },
                reason: None,
                elapsed_ms: (step[3] != 0).then_some(0),
            }
        })
        .collect();
}
pub(super) fn launched(target: String, key: String) -> BuildRecord {
    let mut r = BuildRecord {
        target,
        key: String::new(),
        previous_key: None,
        steps: vec![],
        publication: None,
    };
    project(&mut r, 0, &key, None, false);
    r
}
pub(super) fn edited(r: &mut BuildRecord, key: String, input: Option<BuildInput>, reopened: bool) {
    project(r, 1, &key, input, reopened)
}
pub(super) fn reused(r: &mut BuildRecord) {
    project(r, 2, "", None, false)
}
pub(super) fn relaunched(r: &mut BuildRecord, key: &str) {
    project(r, 3, key, None, false)
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
