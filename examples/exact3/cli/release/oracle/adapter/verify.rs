use crate::{bridge::library as k, parse::Reader};
use exact_diag::Applicability;
use exact_op::{Next, Outcome, Request};
use serde_json::Value;

pub fn verify(request: &Request) -> Outcome {
    with_replays(exact_session::cli::verify(request), false)
}

pub fn wait(request: &Request) -> Outcome {
    with_replays(exact_session::cli::wait(request), true)
}

fn with_replays(mut out: Outcome, waiting: bool) -> Outcome {
    out.next.extend(replays(&out.result, waiting));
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

fn replays(value: &Value, waiting: bool) -> Vec<Next> {
    let data = serde_json::to_vec(value).unwrap();
    let mut tmp = vec![0; data.len()];
    let mut raw = vec![0; data.len()];
    let mut out = vec![0; 128 + data.len()];
    let n = loop {
        let n = if waiting {
            k::xcli_wait(&data, &mut tmp, &mut raw, &mut out)
        } else {
            k::xcli_verify(&data, &mut tmp, &mut raw, &mut out)
        }
        .unwrap();
        if n != -1 {
            break usize::try_from(n).unwrap();
        }
        out.resize(2 * out.len(), 0)
    };
    let mut r = Reader(&out[..n]);
    let mut rows = Vec::new();
    while !r.0.is_empty() {
        let why = r.text();
        for _ in 0..r.num() {
            rows.push(Next {
                argv: argv(&mut r),
                why: why.clone(),
                applicability: Applicability::None,
            });
        }
    }
    rows
}
