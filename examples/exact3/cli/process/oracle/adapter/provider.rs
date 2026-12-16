use crate::parse::Reader;
use exact_diag::Applicability;
use exact_op::{Arg, Next, Outcome, Receipt, Request, Verdict};

impl Loan {
    fn scalar(&mut self, s: &str) {
        self.word(6);
        self.string(s);
    }
    fn request(r: &Request) -> Self {
        let mut w = Self(vec![]);
        w.word(7);
        w.word(5);
        w.word(0);
        for s in [r.host, r.target.as_deref()] {
            match s {
                Some(s) => w.scalar(s),
                None => w.word(0),
            }
        }
        w.word(8);
        w.len(r.flags.len());
        for (k, v) in &r.flags {
            w.string(k);
            w.word(1 + u32::from(*v));
        }
        w.word(8);
        w.len(r.args.len());
        for (k, v) in &r.args {
            w.string(k);
            let Some(v) = v else {
                w.word(0);
                continue;
            };
            w.word(7);
            w.word(2);
            w.word(3);
            match v {
                Arg::String(s) => {
                    w.wide(1);
                    w.scalar(s)
                }
                Arg::Path(p) => {
                    w.wide(2);
                    w.scalar(p.to_str().expect("parsed UTF-8"))
                }
                Arg::Integer(n) => {
                    w.wide(3);
                    w.word(4);
                    w.wide(*n as u64)
                }
            }
        }
        w
    }
    fn decision(o: &Outcome) -> Self {
        let mut w = Self(vec![0; 48]);
        w.at(16);
        w.string("");
        w.commands(&o.findings, &o.next);
        for i in [28, 32, 36, 40, 44] {
            w.at(i);
            w.word(0);
        }
        w
    }
}
fn value(r: &mut Reader, tag: usize) -> Value {
    match tag {
        1 => {
            let mut list = Vec::new();
            loop {
                let child = r.num();
                if child == 2 {
                    return Value::Array(list);
                }
                list.push(value(r, child));
            }
        }
        3 => {
            let mut map = serde_json::Map::new();
            loop {
                match r.num() {
                    4 => return Value::Object(map),
                    5 => {
                        let key = r.text();
                        let child = r.num();
                        map.insert(key, value(r, child));
                    }
                    _ => unreachable!(),
                }
            }
        }
        6 => Value::String(r.text()),
        7 => Value::Null,
        8 => Value::Bool(true),
        9 => Value::from(u64::from_le_bytes(r.take(8).try_into().unwrap())),
        10 => Value::from(i64::from_le_bytes(r.take(8).try_into().unwrap())),
        12 => Value::Bool(false),
        _ => unreachable!(),
    }
}

fn packet(g: &[u8], strict: Option<bool>) -> Vec<u8> {
    let mut cap = g.len() + 1024;
    loop {
        let mut tmp = vec![0; cap];
        let mut b = vec![0; cap];
        let mut t = vec![0; cap];
        let mut order = vec![0; cap / 4];
        let mut dst = vec![0; cap];
        let n = match strict {
            Some(flag) => k::xcli_finish(g, flag, &mut tmp, &mut b, &mut t, &mut order, &mut dst),
            None => k::xcli_receipt_input(g, &mut tmp, &mut b, &mut t, &mut order, &mut dst),
        }
        .unwrap();
        if n == -1 {
            cap *= 2;
            continue;
        }
        dst.truncate(n.try_into().expect("typed packet"));
        return dst;
    }
}
pub(crate) fn receipt_input(req: &Request) -> (bool, Value) {
    let data = packet(&Loan::request(req).0, None);
    let mut r = Reader(&data);
    let strict = r.num() != 0;
    let tag = r.num();
    let input = value(&mut r, tag);
    assert!(r.0.is_empty());
    (strict, input)
}

pub(crate) fn finish(
    verb: Option<&str>,
    outcome: Outcome,
    receipt: Receipt,
    strict: bool,
) -> Envelope {
    let data = packet(&Loan::decision(&outcome).0, Some(strict));
    let mut r = Reader(&data);
    let verdict = [
        Verdict::Pass,
        Verdict::Findings,
        Verdict::Usage,
        Verdict::Environment,
        Verdict::Internal,
    ][r.num()];
    let exit_code = r.num() as i32;
    let next = (0..r.num())
        .map(|_| Next {
            applicability: [
                Applicability::MachineApplicable,
                Applicability::PossiblyWrong,
                Applicability::None,
            ][r.num()],
            why: r.text(),
            argv: (0..r.num()).map(|_| r.text()).collect(),
        })
        .collect();
    assert!(r.0.is_empty());
    Envelope {
        envelope: exact_op::ENVELOPE_VERSION,
        verb: verb.map(str::to_owned),
        verdict,
        exit_code,
        result: outcome.result,
        text: outcome.text,
        findings: outcome.findings,
        next,
        artifacts: outcome.artifacts,
        receipt,
    }
}
