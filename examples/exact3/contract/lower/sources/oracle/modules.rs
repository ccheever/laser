use crate::{LowerError, Lowerer, Pack, PlanBuilder, Ty, TypesId, packet};
use contract_syntax::{File, ModuleDecl, ModuleKind};
use contract_types::ComponentTypes;
include!("module_private.rs");

pub fn vectors() {
    for s in [
        "",
        "invalid",
        r#"{"owner":"\u+041"}"#,
        r#"{"images":{"scheme":"\u+041"}}"#,
        r#"{"\u+06fwner":"x"}"#,
        r#"{"owner":"\u+000"}"#,
        r#"{"effect":true,"x":"\u+041"}"#,
        r#"{"\u+065ffect":true}"#,
        r#"{"effect":true,"\u+061":1}"#,
        r#"{"owners":"x"}"#,
        r#"{"effects":true}"#,
        r#"{"images":{"schemeAB":"q"}}"#,
        r#"{"imagesX":{"scheme":"x"}}"#,
        r#"{"\u006fwner":"\u0041","images":{"scheme":"\u0000"}}"#,
        r#"{"own\u0065rs":"x","effect\u0073":true}"#,
        "[]",
        "null",
        r#"{"effect":1}"#,
        r#"{ "effect":true }"#,
        r#"{"effect":false}"#,
        r#"{"owner":"東京","effect":true,"images":{"scheme":"a:b"}}"#,
        r#"{"owner":null,"images":{"scheme":""}}"#,
        r#"{"effect":true,"effect":false,"owner":"a","owner":"b"}"#,
        r#"{"owner":"","effect":true,"compiledEffect":false}"#,
        r#"{"effect":true,"z":[{"owner":"b"}],"a":-5.0}"#,
        r#"{"\u0065ffect":true,"own\u0065r":"\uD83C\uDF0E"}"#,
    ] {
        for used in [false, true] {
            let mut b = PlanBuilder::new(0, 0);
            let id = b.source("x", &[], TypesId(1));
            b.module(id, ("x", "pkg"), "x", true, false, "", "", s);
            let mut plan = b.plan().clone();
            let mut sources = std::collections::BTreeMap::new();
            if used {
                sources.insert("x".into(), (vec![], Ty::Unit));
            }
            mark_compiled_effects(&mut plan, &sources);
            let sub: serde_json::Value = serde_json::from_str(s).unwrap_or_default();
            let mut text = String::new();
            let mut lens = vec![];
            for v in [&sub["owner"], &sub["images"]["scheme"]] {
                lens.push(v.as_str().map_or(u32::MAX, |s| crate::pack::count(s.len())));
                text.push_str(v.as_str().unwrap_or(""));
            }
            text.push_str(plan.str(plan.modules[0].substitute));
            let mut p = Pack::default();
            p.text(s);
            packet(10, &p, &[used as u32], &lens, &text)
        }
    }
    for flags in [0u32, 4, 8, 16, 32, 48, 64 + 8, 4 + 64, 4 + 1, 1, 1 + 16] {
        for schema in [false, true] {
            for conflict in [false, true] {
                let mut file =
                    contract_syntax::parse("component App:\n  view:\n    text \"app\"\n").unwrap();
                let mut p = Pack::default();
                let types = ComponentTypes::default();
                let mut views = vec![];
                if flags & 32 != 0 {
                    views.push("ext".to_owned());
                }
                for (i, name) in ["z", "a", "b"].iter().enumerate() {
                    let bits = if i == 0 { flags } else { 0 };
                    let pkg = if i == 2 && conflict { "other" } else { "pkg" };
                    let req = if i == 0 && schema { "schema:abc" } else { "" };
                    let owner = if bits & 1 != 0 { "company" } else { "" };
                    let sub = if bits & 1 != 0 {
                        r#"{"owner":"company","images":{"scheme":"photo"}}"#
                    } else {
                        r#"{"images":{"scheme":"photo"}}"#
                    };
                    let m = module(&file, name, bits, pkg, req, sub);
                    file.modules.push(m);
                    for s in [*name, "ext", owner, "photo", pkg, req] {
                        let t = p.text(s);
                        p.rows.extend(t);
                    }
                    p.rows.push(130 | bits);
                }
                let end = p.rows.len();
                for s in &views {
                    let t = p.text(s);
                    p.rows.extend(t);
                }
                let l = Lowerer::new(&file.components[0]);
                let mut expected = vec![];
                match l.selection(&file, &types, views) {
                    Ok(names) => {
                        expected.extend([0, crate::pack::count(names.len())]);
                        for name in names {
                            let i = crate::pack::count(
                                file.modules.iter().position(|m| m.name == name).unwrap(),
                            );
                            expected.extend([i, i, 0]);
                        }
                    }
                    Err(e) => {
                        assert_eq!(e[0].id, "bake-scheme-twice");
                        expected.extend([1, 0, 2]);
                    }
                }
                packet(11, &p, &[0, crate::pack::count(end)], &expected, "")
            }
        }
    }
}

fn module(file: &File, name: &str, bits: u32, pkg: &str, req: &str, sub: &str) -> ModuleDecl {
    ModuleDecl {
        name: name.to_string(),
        declared: name.to_string(),
        package: pkg.into(),
        extension: "ext".into(),
        kind: if bits & 64 != 0 {
            ModuleKind::Event
        } else {
            ModuleKind::Source
        },
        options: vec![],
        words: vec![],
        answers: None,
        args: vec![],
        raised: String::new(),
        hold: 0,
        budget: 0,
        handler: (bits & 8 != 0).then(|| "tick".into()),
        live: false,
        request: req.into(),
        sync: None,
        data_only: bits & 16 != 0,
        imported: bits & 4 != 0,
        view_only: bits & 32 != 0,
        substitute: sub.into(),
        span: file.components[0].span,
    }
}

// Keep each boundary in a one-module file. An unrelated direct use of
// the same extension would also admit the ownerless declaration.
pub fn admission_boundaries() {
    for (owner, view, call, handler, imported, request) in [
        (Some("o"), true, None, false, false, ""),
        (Some(""), true, None, false, false, ""),
        (None, true, None, false, false, ""),
        (None, false, None, false, false, ""),
        (None, false, Some("foo(1)"), false, false, ""),
        (None, false, Some("foo()"), false, false, ""),
        (None, false, None, true, false, "schema"),
        (None, false, None, true, false, "schema:"),
        (None, false, None, true, false, "schema:x"),
        (None, false, None, true, false, "schemax"),
        (None, false, None, true, true, "schema:"),
    ] {
        let mut file = match call {
            Some(call) => contract_syntax::parse(
                &include_str!("products.contract")
                    .replace("from products()", &format!("from {call}")),
            )
            .unwrap(),
            None => contract_syntax::parse("component App:\n  view:\n    text \"app\"\n").unwrap(),
        };
        let name = if call.is_some() { "foo" } else { "f" };
        let mut p = Pack::default();
        for decl in file.collections() {
            if let Some(from) = &decl.served {
                let r = p.text(&from.source);
                p.rows.extend(r);
                p.rows.push(crate::pack::count(from.arguments.len()));
            }
        }
        let start = crate::pack::count(p.rows.len());
        assert_eq!(start, if call.is_some() { 3 } else { 0 });
        let bits =
            u32::from(owner.is_some()) | (u32::from(imported) << 2) | (u32::from(handler) << 3);
        let sub = owner.map_or_else(
            || "{}".to_string(),
            |o| serde_json::json!({"owner":o}).to_string(),
        );
        let mut m = module(&file, name, bits, "pkg", request, &sub);
        m.extension = "e".into();
        let views = if view {
            vec![m.extension.clone()]
        } else {
            vec![]
        };
        for s in [
            name,
            &m.extension,
            owner.unwrap_or(""),
            "",
            &m.package,
            request,
        ] {
            let r = p.text(s);
            p.rows.extend(r);
        }
        p.rows.push(bits | 128);
        file.modules.push(m);
        let end = crate::pack::count(p.rows.len());
        for v in &views {
            let r = p.text(v);
            p.rows.extend(r);
        }
        let lower = Lowerer::new(&file.components[0]);
        let names = lower
            .selection(&file, &ComponentTypes::default(), views)
            .unwrap();
        let mut expected = vec![0, crate::pack::count(names.len())];
        for selected in names {
            assert_eq!(selected, name);
            // The lone output always has ordinal zero. The zero-argument
            // seed wins if present, otherwise the module is the first row.
            expected.extend([0, 0, 0]);
        }
        packet(11, &p, &[start, end], &expected, "")
    }
}
