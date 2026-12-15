use crate::{
    bridge::library as k,
    parse::{CommandLine, Reader},
};
use exact_op::{Outcome, Request};

static G: &[u8] = include_bytes!("grammar.bin");
fn outcome(raw: &[u8]) -> Outcome {
    let mut r = Reader(raw);
    let result = match r.num() {
        0 => {
            let n = r.num();
            let json = serde_json::from_slice(r.take(n)).unwrap();
            Outcome::new(json, r.text())
        }
        1 => Outcome::refused((0..r.num()).map(|_| r.diag()).collect()),
        _ => unreachable!(),
    };
    assert!(r.0.is_empty());
    result
}

pub fn version(_: &Request) -> Outcome {
    let mut dst = vec![0; 256];
    loop {
        let n = k::xcli_version(
            G,
            crate::VERSION.as_bytes(),
            exact_op::ENVELOPE_VERSION,
            exact_diag::ids::ALL.len().try_into().unwrap(),
            &mut dst,
        )
        .unwrap();
        if n != -1 {
            return outcome(&dst[..usize::try_from(n).unwrap()]);
        }
        dst.resize(dst.len() * 2, 0);
    }
}
pub fn help(request: &Request) -> Outcome {
    let line = CommandLine::new(&request.argv[1..]);
    let mut row = vec![0; 128];
    let mut text = vec![0; 8192];
    let mut dst = vec![0; 16384];
    loop {
        let target = request.target.as_deref();
        let n = k::xcli_help(
            G,
            &line.packet,
            target.unwrap_or_default().as_bytes(),
            target.is_some(),
            &mut row,
            &mut text,
            &mut dst,
        )
        .unwrap();
        if n != -1 {
            return outcome(&dst[..usize::try_from(n).unwrap()]);
        }
        text.resize(text.len() * 2, 0);
        row.resize(row.len() * 2, 0);
        dst.resize(dst.len() * 2, 0);
    }
}
