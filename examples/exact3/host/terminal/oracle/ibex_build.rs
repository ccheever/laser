fn main() {
    let compiled = exact_js_ibex_compile::compile_module(
        "terminal.ts",
        r#"
        export function echo(value: string): string { return value; }
        export function fail(value: string): never { throw new Error(value); }
    "#,
    )
    .unwrap();
    std::fs::write(std::env::var_os("TERM_MODULE").unwrap(), compiled.bytes).unwrap();
}
