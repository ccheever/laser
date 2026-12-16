use super::{generated::ffi, growth::next_loan, shallow::Shallow};
use contract_syntax::{ast::vnext::MatchPattern, Expr};

fn walk(input: &Shallow<'_>) -> Vec<u32> {
    let b = &input.data;
    let mut dst = vec![0; 16];
    loop {
        let n = ffi::cp_scope(&b.p, &b.cells, &b.ranges, &b.edges, &mut dst).unwrap();
        if n == u32::MAX {
            dst.resize(next_loan(dst.len()).unwrap(), 0);
            continue;
        }
        assert!(n as usize <= dst.len());
        dst.truncate(n as usize);
        return dst;
    }
}
pub fn operands(e: &Expr) -> Vec<(&Expr, Vec<&str>)> {
    let mut input = Shallow::default();
    input.expr(e);
    let result = walk(&input);
    let mut it = result.into_iter();
    let mut rows = Vec::new();
    while let Some(child) = it.next() {
        let n = it.next().unwrap();
        let names = (0..n)
            .map(|_| input.names[it.next().unwrap() as usize])
            .collect();
        rows.push((input.children[child as usize], names));
    }
    rows
}
pub fn bindings(pattern: &MatchPattern) -> Vec<&str> {
    let mut input = Shallow::default();
    input.arm(pattern, 0);
    walk(&input)[2..]
        .iter()
        .map(|i| input.names[*i as usize])
        .collect()
}
