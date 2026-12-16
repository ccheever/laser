use crate::{bridge::library as k, parse::Reader};
use exact_diag::Applicability;
use exact_op::{Next, Outcome, Request};
use serde_json::Value;

pub fn verify(request: &Request) -> Outcome {
    with_replays(exact_session::cli::verify(request))
}

pub fn wait(request: &Request) -> Outcome {
    with_replays(exact_session::cli::wait(request))
}

fn with_replays(mut out: Outcome) -> Outcome {
    append_replays(&out.result, &mut out.next);
    out
}

fn argv(r: &mut Reader<'_>) -> Vec<String> {
    (0..r.num()).map(|_| r.text()).collect()
}

#[cfg(test)]
fn replay_argv(input: &str) -> Option<Vec<String>> {
    let mut tmp = vec![0; input.len()];
    let mut out = vec![0; 64 + input.len()];
    let len = k::xcli_replay(input.as_bytes(), &mut tmp, &mut out).unwrap();
    (len != 0).then(|| {
        let mut r = Reader(&out[..usize::try_from(len).unwrap()]);
        let row = argv(&mut r);
        assert!(r.0.is_empty());
        row
    })
}

fn append_replays(value: &Value, target: &mut Vec<Next>) {
    let mut cursor = [0; 6];
    let mut rows = k::XcliSessionReplays::default();
    let mut tmp = Vec::new();
    let mut out = vec![0; 128];
    loop {
        let list = &value[["claims", "properties"][cursor[0] as usize]];
        let claim = &list[cursor[1] as usize];
        let inputs = &claim["counterexample"]["inputs"];
        let (items, field) = match cursor[2] {
            0 => (list, None),
            1 => (inputs, claim["verdict"].as_str()),
            2 => (inputs, claim["fact"].as_str()),
            3 => (inputs, inputs[cursor[4] as usize].as_str()),
            _ => unreachable!(),
        };
        let count = items.as_array().map_or(0, Vec::len);
        let bytes = field.unwrap_or_default().as_bytes();
        tmp.resize(bytes.len(), 0);
        let status = k::xcli_session_step(
            &mut rows,
            &mut cursor,
            count.try_into().unwrap(),
            bytes,
            &mut tmp,
            &mut out,
        )
        .unwrap();
        match status {
            0 => break,
            1 => continue,
            -1 => {
                let cap = out.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(cap > out.len());
                out.resize(cap, 0);
            }
            _ => unreachable!(),
        }
    }
    let mut r = Reader(&out[..rows.committed as usize]);
    while !r.0.is_empty() {
        let why = r.text();
        for _ in 0..r.num() {
            target.push(Next {
                argv: argv(&mut r),
                why: why.clone(),
                applicability: Applicability::None,
            });
        }
    }
}
