use exact_engine_api::{CallFailureKind as C, FailureKind as F, Reply};
use exact_session::test_driver::Failure::{self, Call, Fetch};
use std::hint::black_box;
use std::time::Instant;

mod k {
    include!(env!("SES_BINDINGS"));
}

fn sample(k_mode: bool, cases: &[(Failure, String)], rounds: usize) -> (u128, usize) {
    let start = Instant::now();
    let mut total = 0;
    for _ in 0..rounds {
        for (i, (kind, name)) in cases.iter().enumerate() {
            let text = if black_box(k_mode) {
                let mut out = vec![0; name.len() + 64];
                let n =
                    k::ses_failure_reply(black_box(i as u32), black_box(name.as_bytes()), &mut out)
                        .unwrap();
                assert!(n >= 0);
                out.truncate(n as usize);
                String::from_utf8(out).unwrap()
            } else {
                match black_box(*kind).reply(black_box(name)) {
                    Reply::Failed { message, .. } => message,
                    Reply::Called(Err(error)) => error.message,
                    _ => unreachable!(),
                }
            };
            total += black_box(text).len();
        }
    }
    (start.elapsed().as_nanos(), total)
}

fn main() {
    let kinds = [
        Fetch(F::Network),
        Fetch(F::Timeout),
        Fetch(F::Refused),
        Fetch(F::Status),
        Fetch(F::Decode),
        Call(C::UnknownSource),
        Call(C::BadArguments),
        Call(C::Unavailable),
    ];
    let cases: Vec<_> = kinds
        .into_iter()
        .enumerate()
        .map(|(i, f)| (f, format!("source/{i}/")))
        .collect();
    let side = std::env::args().nth(1).unwrap();
    if side != "paired" {
        println!("{:?}", sample(side == "k", &cases, 200000));
        return;
    }
    for i in 0..13 {
        let a = sample(i % 2 == 1, &cases, 20000);
        let b = sample(i % 2 == 0, &cases, 20000);
        let c = sample(false, &cases, 20000);
        assert!(a.1 == b.1 && b.1 == c.1);
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        if i >= 2 {
            println!("{},{},{},{}", r.0, k.0, c.0, r.1);
        }
    }
}
