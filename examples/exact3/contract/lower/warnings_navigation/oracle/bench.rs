use contract_lower::is_module_tag;
use contract_syntax::{Attr, Expr, Node, Span};
use std::hint::black_box;
use std::time::Instant;
struct LowerError {
    id: &'static str,
    message: String,
    span: Span,
}
// This fixture uses only two box-producing tags.
fn metadata(node: &Node) -> bool {
    assert!(matches!(node, Node::Element{tag,..} if tag=="view" || tag=="button"));
    false
}
mod project;
mod tabs;
fn project_tabs(list: &Node) -> project::Tree {
    let mut t = project::Tree::new();
    t.node(list);
    t
}
fn rust(list: &Node) -> Vec<LowerError> {
    let mut out = Vec::new();
    tabs::search_tab(list, &mut out);
    out
}
fn k(t: &project::Tree, b: &mut [u8], r: &mut [u32]) -> u32 {
    wn_ffi::cl_warnings_navigation(&t.w, &t.t, 2, b, r).unwrap()
}
fn main() {
    let tab = |i| element(i, "button", &[("role", "tab"), ("rel", "Search")], vec![]);
    let list = element(1, "view", &[("role", "tablist")], vec![tab(2), tab(3)]);
    let t = project_tabs(&list);
    let mut b = [0; 2048];
    let mut r = [0; 18];
    let expected = rust(&list);
    assert_eq!(expected.len(), 2);
    assert_eq!(k(&t, &mut b, &mut r), 2);
    for (e, row) in expected.iter().zip(r.chunks_exact(9)) {
        assert_eq!(e.id.as_bytes(), &b[row[0] as usize..row[1] as usize]);
        assert_eq!(e.message.as_bytes(), &b[row[2] as usize..row[3] as usize]);
        assert_eq!(e.span, t.spans[row[8] as usize]);
    }
    let mode = std::env::args().nth(1).unwrap();
    let count = 20000;
    let start = Instant::now();
    for _ in 0..count {
        match mode.as_str() {
            "rust" => {
                black_box(rust(black_box(&list)));
            }
            "k" => {
                black_box(k(black_box(&t), black_box(&mut b), black_box(&mut r)));
            }
            "pack" => {
                black_box(k(
                    &project_tabs(black_box(&list)),
                    black_box(&mut b),
                    black_box(&mut r),
                ));
            }
            _ => unreachable!(),
        }
    }
    println!("{} {} {}", mode, count, start.elapsed().as_nanos());
}
