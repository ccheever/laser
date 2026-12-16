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

pub fn row(op: &crate::spec::OpSpec) -> serde_json::Value {
    let (loan, rows) = crate::bridge::pack::Loan::table(std::slice::from_ref(op));
    let mut tape = vec![0; 32768];
    let mut result = vec![0; 16384];
    let mut doc = vec![0; 32768];
    let mut dst = vec![0; 16384];
    loop {
        let n = k::xcli_row(&loan.0, rows[0], &mut tape, &mut result, &mut doc, &mut dst).unwrap();
        if n >= 0 {
            return serde_json::from_slice(&dst[..n as usize]).unwrap();
        }
        if (-4..=-2).contains(&n) {
            crate::schema::failure(&loan.0, rows[0], &mut tape, &mut result, &mut dst);
        }
        assert_eq!(n, -1);
        tape.resize(tape.len() * 2, 0);
        result.resize(result.len() * 2, 0);
        doc.resize(doc.len() * 2, 0);
        dst.resize(dst.len() * 2, 0);
    }
}

pub fn operations(request: &Request) -> Outcome {
    let line = CommandLine::new(&request.argv[1..]);
    let target = request.target.as_deref();
    let mut tape = vec![0; 32768];
    let mut result = vec![0; 16384];
    let mut doc = vec![0; 32768];
    let mut dst = vec![0; if target.is_some() { 16384 } else { 524288 }];
    loop {
        let n = k::xcli_operations(
            G,
            &line.packet,
            target.unwrap_or_default().as_bytes(),
            target.is_some(),
            &mut tape,
            &mut result,
            &mut doc,
            &mut dst,
        )
        .unwrap();
        if n >= 0 {
            return outcome(&dst[..n as usize]);
        }
        assert_eq!(n, -1);
        tape.resize(tape.len() * 2, 0);
        result.resize(result.len() * 2, 0);
        doc.resize(doc.len() * 2, 0);
        dst.resize(dst.len() * 2, 0);
    }
}

pub fn explain(request: &Request) -> Outcome {
    let line = CommandLine::new(&request.argv[1..]);
    let target = request.target.as_deref();
    let mut nodes = vec![0; 16384];
    let mut bytes = vec![0; 65536];
    let mut tape = vec![0; 32768];
    let mut temp = vec![0; 32768];
    let mut dst = vec![0; 16384];
    loop {
        let n = k::xcli_explain(
            &line.packet,
            target.unwrap_or_default().as_bytes(),
            target.is_some(),
            &mut nodes,
            &mut bytes,
            &mut tape,
            &mut temp,
            &mut dst,
        )
        .unwrap();
        if n >= 0 {
            return outcome(&dst[..n as usize]);
        }
        assert_eq!(n, -1, "invalid static diagnostic archive");
        nodes.resize(nodes.len() * 2, 0);
        bytes.resize(bytes.len() * 2, 0);
        tape.resize(tape.len() * 2, 0);
        temp.resize(temp.len() * 2, 0);
        dst.resize(dst.len() * 2, 0);
    }
}
