mod view;
#[path="emit_view/errors.rs"] mod errors;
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
    let mut mode = mode;
    let bytes = if mode != 16 && p.redecode().is_err() {
        // No table lookups before the dependency's refusal.
        mode = 21;
        errors::project(&p.redecode().unwrap_err())
    } else {
        view::view(p, extra, exports, |body|p.read_code(body).0)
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

#[test]
fn module_options() {
    use exact_plan::{TypesId, builder::PlanBuilder};
    let src = "type Upload = {\n  myKey: string,\n  kind: enum<\"on\", \"off\">,\n  old: option<enum<\"a\", \"b\">>,\n}\ncomponent App\n  view\n    text \"ok\"\n";
    let p = compile(src).unwrap();
    let ty = TypesId(
        p.types
            .iter()
            .position(|t| p.str(t.name) == "Upload")
            .unwrap() as u32,
    );
    for (i,sub) in [
        r#"{"owner":"mine","json":{"options":["myKey"],"answers":true},"toolInputs":[{"z":1,"a":[true]}, {"a":[true],"z":1}]}"#,
        r#"{"owner":"a\"b","json":{"options":["kind"]}}"#,
        r#"{"json":{"options":["none"]}}"#,
        "null",
    ].iter().enumerate() {
        let mut b=PlanBuilder::from_plan(p.clone());
        let source=b.source("myCall",&[ty],ty);
        b.module(source,("example","@fixture/example"),"call",i==0,i==1,"never","",sub);
        let app=b.finish().unwrap();
        module_rust(&app).unwrap();
        typescript(&app).unwrap();
    }
}

#[test]
fn tokens_and_exports() {
    use exact_plan::builder::PlanBuilder;
    let mut b=PlanBuilder::from_plan(compile("component App\n  view\n    text \"hi\"\n").unwrap());
    b.theme_entry("accent","","#ffffff");
    b.theme_entry("concealed","","#000000");
    b.theme_entry("system","-exact-secondary-label","#ffffff");
    b.theme_entry("mix(a,b)","","#000000");
    b.theme_entry("param.Speed","","#ffffff");
    let p=b.finish().unwrap();
    typescript(&p).unwrap();
    typescript_exporting(&p, Some(&["accent".into(),"Secondary-Label".into()]), &[]).unwrap();
}
