use contract_syntax::{Binds, Node, parse};
fn emit(b: Binds<'_>) {
    let n = b.iter().count();
    println!("{n} {}", b.is_empty());
}
pub(crate) fn main() {
    let file = parse(&std::fs::read_to_string("case0").unwrap()).unwrap();
    for node in Node::walk(&file.components[0].view) {
        for (_, b) in node.scoped_child_lists() {
            emit(b);
        }
    }
    let file = parse(&std::fs::read_to_string("case1").unwrap()).unwrap();
    for expr in file.components[0].derives[0].expr.walk() {
        for (_, b) in expr.scoped_operands() {
            emit(b);
        }
    }
}
