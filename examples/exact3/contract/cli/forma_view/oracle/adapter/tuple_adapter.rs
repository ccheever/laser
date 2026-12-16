use crate::fv::Loan;
use crate::fv_bindings as k;

pub fn loans(f: &exact_forma::Folding, name: &str) -> (Vec<u8>, Vec<u8>) {
    let mut trace = Loan::default();
    trace.text(name);
    trace.num(f.tuples.try_into().unwrap());
    trace.num(f.tokens.len().try_into().unwrap());
    for token in &f.tokens {
        let by = &token.by_tuple;
        trace.text(&token.name);
        trace.num(by.at.len().try_into().unwrap());
        trace.num(by.reads.len().try_into().unwrap());
        for &index in &by.at {
            trace.num(index.into());
        }
        for (edges, bases) in &by.reads {
            trace.num(edges.len().try_into().unwrap());
            trace.num(bases.len().try_into().unwrap());
            for &edge in edges {
                trace.num(edge);
            }
            for base in bases {
                trace.text(base);
            }
        }
    }
    let mut axes = Loan::default();
    axes.axes(&f.design.axes);
    (trace.packet(), axes.packet())
}

pub fn by_tuple(f: &exact_forma::Folding, name: &str) -> Vec<serde_json::Value> {
    let (trace, axes) = loans(f, name);
    let mut dst = vec![0; 256];
    loop {
        let n = k::cli_fv_tuples(&trace, &axes, &mut dst).unwrap();
        if n == -1 && dst.len() < u32::MAX as usize {
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        assert!(n >= 0, "invalid tuple trace {n}");
        return serde_json::from_slice(&dst[..n as usize]).unwrap();
    }
}
