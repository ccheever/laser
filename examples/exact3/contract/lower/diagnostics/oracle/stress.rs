// Costly shapes with full ordered results checked against Rust.
use super::*;
use std::time::Instant;

fn compare_tree(label: &str, file: &File) {
    let start = Instant::now();
    let want = lint_unused(file);
    let rust = start.elapsed();
    let start = Instant::now();
    let got = crate::cd_lint::lint_unused(file);
    let k = start.elapsed();
    assert_eq!(got, want, "{label}");
    eprintln!(
        "{label} errors={} rust_ns={} k_ns={}",
        got.len(),
        rust.as_nanos(),
        k.as_nanos()
    );
}

#[test]
fn stress() {
    // Every newly reached declaration precedes its user.
    let mut source = String::from(
        "component App\n  view\n    Child1024()\ncomponent Child0\n  view\n    text \"reachable\" color=\"notacolor\"\n",
    );
    for i in 1..=1024 {
        source.push_str(&format!(
            "component Child{i}\n  view\n    Child{}()\n",
            i - 1
        ));
    }
    let file = contract_syntax::parse(&source).unwrap();
    assert!(lint_unused(&file).is_empty());
    compare_tree("reach-1024", &file);
    let mut source =
        String::from("component App\n  view\n    text \"root\"\ncomponent Spare\n  view\n");
    source.push_str(&"    text \"ok\" color=\"red\"\n".repeat(4096));
    source.push_str(&"    text \"error\" color=\"notacolor\"\n".repeat(21));
    let file = contract_syntax::parse(&source).unwrap();
    assert_eq!(lint_unused(&file).len(), 20);
    compare_tree("filter-4117", &file);
    let mut file=contract_syntax::parse("component App\n  view\n    text \"root\"\ncomponent Spare\n  view\n    column border=\"bad\"\n").unwrap();
    let Node::Element { attrs, .. } = &mut file.components[1].view[0] else {
        panic!()
    };
    let a = &mut attrs[0];
    let span = a.span;
    let mut expr = a.value.clone();
    for _ in 0..96 {
        expr = Expr::Ternary(
            Box::new(Expr::Bool(true, span)),
            Box::new(expr),
            Box::new(a.value.clone()),
            span,
        );
    }
    a.value = expr;
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(move || compare_tree("ternary-96", &file))
        .unwrap()
        .join()
        .unwrap();
}
