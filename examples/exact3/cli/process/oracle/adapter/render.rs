use crate::bridge::library as k;
include!("loan.rs");
pub fn envelope(e: &Envelope) -> String {
    let Loan(g) = Loan::envelope(e);
    let mut dst = vec![0; g.len() + 1024];
    let mut tmp = vec![0; g.len() + 1024];
    let mut stack = vec![0; 192];
    let mut t = vec![0; if e.findings.is_empty() { 0 } else { 32768 }];
    let mut b = vec![0; t.len() * 4];
    loop {
        let rc = k::xcli_render(&g, &mut t, &mut b, &mut stack, &mut tmp, &mut dst).unwrap();
        if rc != -1 {
            dst.truncate(usize::try_from(rc).expect("envelope loan"));
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(dst.len() * 2, 0);
        tmp.resize(tmp.len() * 2, 0);
        stack.resize(stack.len() * 2, 0);
        t.resize(t.len() * 2, 0);
        b.resize(b.len() * 2, 0);
    }
}
