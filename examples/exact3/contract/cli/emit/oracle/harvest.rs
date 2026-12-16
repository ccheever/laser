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

// Regression inputs from the independent audit. Use stock answers for the
// whole declaration or refusal, including the order of competing errors.
#[test]
fn audit_inputs() {
    use exact_plan::{TypeKind, builder::PlanBuilder};
    let base = compile("component App\n  view\n    text \"test\"\n").unwrap();
    let emit = |p: &Plan, flags: u32| {
        p.redecode().unwrap();
        rust_with_options(p, &Default::default(), &RustOptions {
            value_crate: if flags & 1 == 0 { ValueCrate::DataSeam } else { ValueCrate::Plan },
            emit_value: flags & 2 != 0,
            emit_sources: flags & 4 != 0,
            emit_json: flags & 8 != 0,
        })
    };
    for case in 0..6 {
        let mut b = PlanBuilder::from_plan(base.clone());
        let number = b.primitive(TypeKind::Number);
        let string = b.primitive(TypeKind::String);
        let ret = b.record("", &[("x", number)]);
        let param = b.record("", &[("y", string)]);
        let nested = b.option(ret);
        match case {
            0 => b.source("load", &[param], ret),
            1 => b.source("load", &[], ret),
            2 => b.source("load", &[param], nested),
            3 => b.source("load", &[number, param], string),
            4 => b.source("exactTime", &[param], ret),
            _ => {
                let list = b.list(ret);
                let wrapped = b.option(list);
                b.source("load", &[], wrapped)
            }
        };
        let p = b.finish().unwrap();
        if case == 4 {
            emit(&p, 6).unwrap();
        } else {
            for flags in [6, 7, 14, 15] {
                let error = emit(&p, flags).unwrap_err();
                let bad = if case == 3 {param} else {ret};
                assert_eq!(error, format!("type {} is a record with no shape name", bad.0));
            }
        }
    }
    for (shape, flags) in [("ContractJson", 8), ("dispatch_source", 6), ("Sources", 6), ("ContractValue", 2)] {
        let mut b = PlanBuilder::from_plan(base.clone());
        let n = b.primitive(TypeKind::Number);
        b.record(shape, &[("field", n)]);
        b.source("read", &[], n);
        let p = b.finish().unwrap();
        assert!(emit(&p, flags).unwrap_err().contains(shape));
        emit(&p, 0).unwrap();
    }
    let mut b = PlanBuilder::from_plan(base);
    let n = b.primitive(TypeKind::Number);
    for name in ["Zulu", "Dup", "Alpha", "Dup", "T0", "T", "T9a", "__internal", "a__b"] {
        b.record(name, &[("v", n)]);
    }
    b.source("getX", &[], n);
    b.source("get_x", &[], n);
    for name in ["param", "param.", "param.X", "accent", "accent", "mix(a,b)"] {
        b.theme_entry(name, "", "#ffffff");
    }
    b.theme_entry("one", "-exact-label", "#ffffff");
    b.theme_entry("two", "-exact-label", "#111111");
    let p = b.finish().unwrap();
    emit(&p, 0).unwrap();
    emit(&p, 6).unwrap_err();
    typescript(&p).unwrap();
    typescript_exporting(&p, Some(&["accent".into(), "label".into()]), &[]).unwrap();
    let p = compile("type ResultRow = {\n  value: number,\n}\ncomponent App\n  mutation outcome as shape ResultRow\n  action run\n    send outcome = write(0.25, true)\n  view\n    text \"hi\"\n").unwrap();
    let text = typescript(&p).unwrap();
    assert!(text.contains("export type MutationSource = \"write\";"));
}

// Round two. Capture the whole public answer on both sides of each guard.
#[test]
fn call_record_roots() {
    use exact_plan::{TypeKind, builder::PlanBuilder};
    for reached in [false, true] {
        let mut b = PlanBuilder::from_plan(compile("component App\n  view\n    text \"test\"\n").unwrap());
        let n = b.primitive(TypeKind::Number);
        let opt = b.record("Opt", &[("x", n)]);
        if reached { b.record("Outer", &[("child", opt)]); }
        let p = b.finish().unwrap();
        for hidden in [false, true] {
            let mut calls = BTreeSet::from(["Missing".into()]);
            if hidden { calls.insert("Opt".into()); }
            let opts = RustOptions { value_crate: ValueCrate::DataSeam, emit_value: false,
                                    emit_sources: false, emit_json: false };
            let result = rust_with_options(&p, &calls, &opts).unwrap();
            assert_eq!(result.contains("struct Opt "), reached || !hidden);
            if hidden && !reached { assert_eq!(result.lines().count(), 2); }
            rust(&p, &calls).unwrap();
            rust_json(&p, &calls).unwrap();
        }
    }
}

#[test]
fn reserved_order() {
    use exact_plan::{TypeKind, builder::PlanBuilder};
    for names in [&["ContractValue","ContractJson"][..],
                  &["Sources","dispatch_source","ContractJson"],
                  &["dispatch_source","ContractJson"]] {
        let mut b = PlanBuilder::from_plan(compile("component App\n  view\n    text \"test\"\n").unwrap());
        let n = b.primitive(TypeKind::Number);
        for name in names.iter().rev() { b.record(name, &[("x", n)]); }
        b.source("read", &[], n);
        let p = b.finish().unwrap();
        for flags in [0, 2, 6, 8, 10, 11, 14, 15] {
            let opts = RustOptions {
                value_crate: if flags & 1 == 0 {ValueCrate::DataSeam} else {ValueCrate::Plan},
                emit_value: flags & 2 != 0, emit_sources: flags & 4 != 0, emit_json: flags & 8 != 0,
            };
            let answer = rust_with_options(&p, &Default::default(), &opts);
            if flags & (if names.len()==2 && names[0]=="ContractValue" {2} else {4}) != 0 {
                assert!(answer.unwrap_err().contains(&format!("shape `{}`", names[0])));
            } else if opts.emit_json {
                assert!(answer.unwrap_err().contains("ContractJson"));
            } else { answer.unwrap(); }
        }
    }
}

#[test]
fn export_boundary() {
    use exact_plan::{TypeKind, builder::PlanBuilder};
    for name in ["_", "__", "__x", "_x"] {
        let mut b = PlanBuilder::from_plan(compile("component App\n  view\n    text \"test\"\n").unwrap());
        let n = b.primitive(TypeKind::Number);
        b.record(name, &[("x", n)]);
        b.record("", &[("y", n)]);
        let p = b.finish().unwrap();
        for text in [typescript(&p).unwrap(), typescript_exporting(&p, Some(&[]), &[]).unwrap()] {
            assert_eq!(text.contains(&format!("export type {name} ")), !name.starts_with("__"));
        }
    }
}

#[test]
fn call_before_send() {
    use exact_plan::{Opcode, Stdlib, MutationsId, asm::Asm, builder::PlanBuilder};
    assert_eq!(Opcode::Call as u8, 33);
    let base = compile("type ResultRow = {\n  value: number,\n}\ncomponent App\n  mutation outcome as shape ResultRow\n  view\n    text \"hi\"\n").unwrap();
    for call in [false, true] {
        let mut b = PlanBuilder::from_plan(base.clone());
        let mut asm = Asm::new();
        if call { asm.list(0).call(Stdlib::Length); } else { asm.number(0.0); }
        asm.send(MutationsId(0), b.str("afterCall"), 1);
        let body = b.code(asm);
        b.action("run", &[], &[], body);
        let p = b.finish().unwrap();
        p.redecode().unwrap();
        for text in [typescript(&p).unwrap(), typescript_exporting(&p, Some(&[]), &[]).unwrap()] {
            assert!(text.contains("export type MutationSource = \"afterCall\";"));
        }
    }
}
