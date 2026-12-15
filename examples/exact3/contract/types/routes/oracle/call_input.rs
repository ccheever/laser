use contract_syntax::Expr;
use exact_plan::Stdlib;
pub fn signature(f: Stdlib, mode: u32, table: bool) -> (Vec<u32>, String) {
    let mut p = vec![mode, table as u32];
    let mut s = String::new();
    for word in f
        .params()
        .iter()
        .copied()
        .chain(std::iter::once(f.returns()))
    {
        p.push(word.len() as u32);
        s.push_str(word)
    }
    (p, s)
}
pub fn window(args: &[Expr], table: bool) -> (Vec<u32>, String) {
    let mut p = vec![table as u32];
    let mut s = String::new();
    for arg in args {
        match arg {
            Expr::NamedArg(n, _, _) => {
                p.extend([1, n.len() as u32, 0]);
                s.push_str(n)
            }
            _ => p.extend([0, 0, 0]),
        }
    }
    (p, s)
}
