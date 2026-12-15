mod view;
pub use contract::{RustOptions, ValueCrate, compile, compile_path, compile_path_source_all};
use exact_plan::Plan;
use std::collections::BTreeSet;
type Answer = Result<String, String>;
fn capture(
    p: &Plan,
    mode: u32,
    extra: &[String],
    exports: Option<&[String]>,
    result: Answer,
) -> Answer {
    use std::io::Write;
    let bytes = if mode != 16 && p.redecode().is_err() {
        // No table lookups before the dependency's refusal.
        format!("{:?}", p.redecode().unwrap_err()).into_bytes()
    } else {
        view::view(p, extra, exports)
    };
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("CAPTURE").unwrap())
        .unwrap();
    let (ok, text) = match &result {
        Ok(s) => (1, s),
        Err(s) => (0, s),
    };
    let label = std::thread::current().name().unwrap().to_owned();
    writeln!(f, "{}", serde_json::json!([label, mode, bytes, ok, text])).unwrap();
    result
}
pub fn rust(p: &Plan, c: &BTreeSet<String>) -> Answer {
    capture(
        p,
        18,
        &c.iter().cloned().collect::<Vec<_>>(),
        None,
        contract::rust(p, c),
    )
}
pub fn rust_json(p: &Plan, c: &BTreeSet<String>) -> Answer {
    capture(
        p,
        19,
        &c.iter().cloned().collect::<Vec<_>>(),
        None,
        contract::rust_json(p, c),
    )
}
pub fn rust_with_options(p: &Plan, c: &BTreeSet<String>, o: &RustOptions) -> Answer {
    let mode = (o.value_crate as u32)
        + 2 * (o.emit_value as u32)
        + 4 * (o.emit_sources as u32)
        + 8 * (o.emit_json as u32);
    capture(
        p,
        mode,
        &c.iter().cloned().collect::<Vec<_>>(),
        None,
        contract::rust_with_options(p, c, o),
    )
}
pub fn module_rust(p: &Plan) -> Answer {
    capture(p, 16, &[], None, contract::module_rust(p))
}
pub fn typescript(p: &Plan) -> Answer {
    capture(p, 17, &[], None, contract::typescript(p))
}
pub fn typescript_exporting(p: &Plan, e: Option<&[String]>, r: &[String]) -> Answer {
    capture(p, 20, r, e, contract::typescript_exporting(p, e, r))
}

#[test]
fn combinations() {
    let mut seed = 191u32;
    for mode in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let src = format!(
            "type Row{seed} = {{\n  myValue: string?,\n}}\ncomponent App\n  resource stats = loadStats(\"a\", 2) as shape Row{seed}\n  view\n    text \"hi\"\n"
        );
        let p = compile(&src).unwrap();
        let _ = rust_with_options(
            &p,
            &Default::default(),
            &RustOptions {
                value_crate: if mode & 1 != 0 {
                    ValueCrate::Plan
                } else {
                    ValueCrate::DataSeam
                },
                emit_value: mode & 2 != 0,
                emit_sources: mode & 4 != 0,
                emit_json: mode & 8 != 0,
            },
        );
        if mode == 0 {
            typescript_exporting(
                &p,
                Some(&[]),
                &["loadStats".into(), "xyz".into(), "loadStats".into()],
            )
            .unwrap();
            module_rust(&p).unwrap();
        }
    }
}
