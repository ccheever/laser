// A foreign Value is materialized only from K's completed JSON. All
// merging, sorting, escaping and validation happen before publication.
use crate::{
    bridge::{library as k, pack::Loan},
    spec::OpSpec,
};
use serde_json::Value;

pub fn input(op: &OpSpec) -> Value {
    let (loan, rows) = Loan::table(std::slice::from_ref(op));
    let mut dst = vec![0; 2048];
    loop {
        let n = k::xcli_input(&loan.0, rows[0], &mut dst).unwrap();
        if n >= 0 {
            return serde_json::from_slice(&dst[..n as usize]).unwrap();
        }
        assert_eq!(n, -1);
        dst.resize(2 * dst.len(), 0);
    }
}
pub fn output(op: &OpSpec) -> Value {
    let (loan, rows) = Loan::table(std::slice::from_ref(op));
    let mut tape = vec![0; 32768];
    let mut result = vec![0; 16384];
    let mut doc = vec![0; 32768];
    let mut dst = vec![0; 16384];
    loop {
        let n =
            k::xcli_output(&loan.0, rows[0], &mut tape, &mut result, &mut doc, &mut dst).unwrap();
        match n {
            -1 => {
                doc.resize(doc.len() * 2, 0);
                result.resize(result.len() * 2, 0);
                tape.resize(tape.len() * 2, 0);
                dst.resize(dst.len() * 2, 0);
            }
            -2 => panic!("the output of `{}` is not JSON", op.verb),
            -3 => panic!("`{}` output shadows a record definition", op.verb),
            -4 => panic!("the refused result of `{}` is not JSON", op.verb),
            -5 => panic!("missing record or envelope fields"),
            _ => return serde_json::from_slice(&dst[..n.try_into().unwrap()]).unwrap(),
        }
    }
}
