// Built alongside the adapter in scratch. Every K call has a negative control.
fn main() {
    use exact_js_ibex_compile as oracle;
    assert_eq!(PACKAGE_MAX_FUNCTIONS, oracle::PACKAGE_MAX_FUNCTIONS);
    let s = "const x = 1; export {x};";
    let range = s.find("export").unwrap()..s.len();
    let input = BundleInput::admit(s, range.clone(), &[]).unwrap();
    let expected = oracle::BundleInput::admit(s, range.clone(), &[]).unwrap();
    let a = compile_bundle("a.js", &input, Some(range.clone())).unwrap();
    let b = oracle::compile_bundle("a.js", &expected, Some(range)).unwrap();
    assert_eq!(a.bytes, b.bytes);
    assert_eq!(a.name, b.name);
    assert_eq!(a.format, b.format);
    let f = "export function f(x) { return x.length * 3; }";
    assert_eq!(
        compile_module("f.ts", f).unwrap().bytes,
        oracle::compile_module("f.ts", f).unwrap().bytes
    );
    let graph = [("q", ""), ("a.js", s), ("a.js", "")];
    assert_eq!(
        compile_module_graph("a.js", &graph).unwrap().bytes,
        oracle::compile_module_graph("a.js", &graph).unwrap().bytes
    );
    assert_eq!(
        compile_module_graph("absent", &graph).unwrap_err(),
        oracle::compile_module_graph("absent", &graph).unwrap_err()
    );
}
