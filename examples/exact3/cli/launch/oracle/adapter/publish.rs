pub fn web_output(e: &Envelope, json: bool) -> Vec<u8> {
    let Loan(g) = Loan::envelope(e);
    let extra = extra(e);
    let mut stack = vec![0; 192];
    let mut tmp = vec![0; 1024 + 2 * g.len()];
    let mut dst = vec![0; tmp.len() + extra.len()];
    let mut t = vec![0; 32768];
    let mut b = vec![0; 131072];
    loop {
        let n = k::xcli_web_print(
            json, &g, &extra, &mut t, &mut b, &mut stack, &mut tmp, &mut dst,
        )
        .unwrap();
        if n != -1 {
            dst.truncate(n.try_into().expect("typed output"));
            return dst;
        }
        stack.resize(stack.len() * 2, 0);
        tmp.resize(tmp.len() * 2, 0);
        dst.resize(dst.len() * 2, 0);
        t.resize(t.len() * 2, 0);
        b.resize(b.len() * 2, 0);
    }
}
