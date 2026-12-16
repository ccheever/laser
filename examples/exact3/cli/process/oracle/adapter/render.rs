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

pub(crate) fn extra(e: &Envelope) -> Vec<u8> {
    let mut r = Loan(vec![]);
    r.word(e.envelope);
    r.opt(&e.verb, |w, s| w.string(s));
    r.value(&e.result);
    r.0
}

pub(crate) fn json(e: &Envelope) -> Vec<u8> {
    let Loan(g) = Loan::envelope(e);
    let extra = extra(e);
    let mut stack = vec![0; 192];
    let mut tmp = vec![0; 2 * (g.len() + extra.len()) + 1024];
    let mut dst = vec![0; 2 * tmp.len()];
    loop {
        let n = k::xcli_process_json(&g, &extra, &mut stack, &mut tmp, &mut dst).unwrap();
        if n != -1 {
            let n = usize::try_from(n).expect("typed envelope");
            dst.truncate(n);
            return dst;
        }
        stack.resize(stack.len() * 2, 0);
        tmp.resize(tmp.len() * 2, 0);
        dst.resize(dst.len() * 2, 0);
    }
}
include!("provider.rs");
pub(crate) fn dev_diagnostic(item: &Diagnostic) -> String {
    let mut fields = Loan(vec![]);
    fields.list(std::slice::from_ref(item), Loan::diagnostic);
    let mut t = vec![0; 32768];
    let mut b = vec![0; 131072];
    let mut stack = vec![0; 192];
    let mut tmp = vec![0; fields.0.len() + 1024];
    let mut dst = vec![0; tmp.len()];
    loop {
        let size =
            k::xcli_dev_diagnostic(&fields.0, &mut t, &mut b, &mut stack, &mut tmp, &mut dst)
                .unwrap();
        if size != -1 {
            dst.truncate(size.try_into().expect("diagnostic fields"));
            return String::from_utf8(dst).unwrap();
        }
        t.resize(t.len() * 2, 0);
        b.resize(b.len() * 2, 0);
        stack.resize(stack.len() * 2, 0);
        tmp.resize(tmp.len() * 2, 0);
        dst.resize(dst.len() * 2, 0);
    }
}
