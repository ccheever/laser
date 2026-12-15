use crate::{
    harvest::record_bytes,
    schema_input::{namespaces, source, Loan},
    Shapes, Ty,
};
use contract_syntax::ast::vnext::{
    LoadedDataFile, RefinementKind, RefinementTarget, ScalarRefinement, StaticDataFormat,
};
use contract_syntax::File;

pub fn file(ty: &str, body: &str) -> File {
    contract_syntax::parse(&format!(
        "data item: {ty} {body}\ncomponent App:\n  view:\n    text \"ok\"\n"
    ))
    .unwrap()
}
pub fn load(file: &mut File, format: StaticDataFormat, text: &str) {
    file.names.vnext_mut().data_decls[0].loaded = Some(LoadedDataFile {
        format,
        display_path: "docs/α.md".into(),
        text: text.into(),
    })
}
fn probe(file: &File, s: &Shapes) {
    let d = &file.data_decls()[0];
    let (p, b) = namespaces(s);
    #[cfg(not(ct_adapted))]
    let observed = super::declare(file, &mut s.clone());
    #[cfg(not(ct_adapted))]
    let (code, msg) = match &observed {
        Err(e) if e.id == "type-duplicate-data" => (1, e.message.clone().into_bytes()),
        _ => (0, format!("data `{}`", d.name).into_bytes()),
    };
    #[cfg(ct_adapted)]
    let (code, msg) = crate::dt::ask(
        crate::dt::k::ct_data_start,
        &p,
        d.name.as_bytes(),
        &b,
        "",
        &[],
    );
    record_bytes("start", &p, d.name.as_bytes(), &b, "", &[], code, &msg);
    if code != 0 {
        return;
    }
    let Ok(t) = s.resolve_value(&d.ty, &String::from_utf8(msg).unwrap()) else {
        return;
    };
    let mut q = Loan::new(0, &d.name, &t, s, &[]);
    source(&mut q, d);
    let path = d.loaded.as_ref().map_or("", |v| v.display_path.as_str());
    #[cfg(not(ct_adapted))]
    let (mode, text) = match observed {
        Err(e) => (
            [
                "",
                "",
                "",
                "data-nested-option",
                "data-unresolved-path",
                "data-text-type",
                "data-file-too-large",
            ]
            .iter()
            .position(|id| *id == e.id)
            .unwrap_or_else(|| panic!("{e:?}")) as u32,
            e.message.into_bytes(),
        ),
        Ok(_) if d.inline_expr.is_some() => (1, format!("data {}", d.name).into_bytes()),
        Ok(_) => (
            if d.loaded.as_ref().unwrap().format == StaticDataFormat::Text {
                2
            } else {
                0
            },
            path.as_bytes().to_vec(),
        ),
    };
    #[cfg(ct_adapted)]
    let (mode, text) = crate::dt::ask(
        crate::dt::k::ct_data_source,
        &q.p,
        d.path.as_bytes(),
        &q.names,
        path,
        &[],
    );
    record_bytes(
        "source",
        &q.p,
        d.path.as_bytes(),
        &q.names,
        path,
        &[],
        mode,
        &text,
    );
    if mode == 2 && d.loaded.as_ref().unwrap().text.len() < 1000 {
        let bytes = d.loaded.as_ref().unwrap().text.as_bytes();
        q.p[0] = mode;
        #[cfg(not(ct_adapted))]
        let (code, output) = {
            let mut map = s.clone();
            super::declare(file, &mut map).unwrap();
            (0, map.static_data[&d.name].1.to_vec())
        };
        #[cfg(ct_adapted)]
        let (code, output) =
            crate::dt::ask(crate::dt::k::ct_data_eval, &q.p, bytes, &q.names, path, &[]);
        record_bytes("eval", &q.p, bytes, &q.names, path, &[], code, &output)
    }
}
pub fn run() {
    use StaticDataFormat::*;
    let mut s = Shapes::default();
    let mut item = file("number", "= 3");
    probe(&item, &s);
    for n in ["a", "item2", "it", "β", "item"] {
        s.declared.insert(n.into());
        probe(&item, &s)
    }
    s.declared.remove("item");
    s.tagged_enums.insert("item".into(), vec![]);
    probe(&item, &s);
    s.tagged_enums.clear();
    s.static_data
        .insert("item".into(), (Ty::Number, vec![3].into()));
    probe(&item, &s);
    let s = Shapes::default();
    load(&mut item, Text, "ignored");
    probe(&item, &s);
    for t in [
        "string",
        "string[]",
        "number",
        "number[2]",
        "option<string>",
    ] {
        let mut f = file(t, "from \"./data.json\"");
        probe(&f, &s);
        load(&mut f, Text, "αβ\n");
        probe(&f, &s);
        let sample = match t {
            "string" => "\"a\"",
            "string[]" => "[\"a\"]",
            "number" => "3",
            "number[2]" => "[0,1]",
            _ => "null",
        };
        load(&mut f, Json, sample);
        probe(&f, &s);
    }
    for n in [0, 1, 16777215, 16777216, 16777217] {
        let mut f = file("string", "from \"./data.md\"");
        load(&mut f, Text, &"a".repeat(n));
        probe(&f, &s)
    }
}
pub fn applications() {
    use StaticDataFormat::*;
    fn observe(f: &File) {
        let mut s = Shapes::default();
        let r = super::declare(f, &mut s);
        println!("{:?} {:?}", r, s.static_data)
    }
    for (t, v) in [
        ("number", "-7"),
        ("number", "1 + 2"),
        ("string", "3"),
        ("number[]", "[0,1,-2]"),
        ("number[2]", "[1,2,3]"),
        ("bool", "true"),
    ] {
        let mut f = file(t, &format!("= {v}"));
        observe(&f);
        let mut next = f.data_decls()[0].clone();
        next.name = "other".into();
        next.inline_expr = Some(contract_syntax::Expr::Ident("item".into(), next.span));
        f.names.vnext_mut().data_decls.push(next);
        observe(&f);
        f.names.vnext_mut().data_decls[1].name = "item".into();
        observe(&f);
    }
    for (t, v, format) in [
        ("number", "0.3", Json),
        ("string", "", Text),
        ("number", "n", Text),
        ("number", "false", Json),
        ("string[]", "[\"π\",0]", Json),
        ("number", "{\"x\":0,\"x\":1}", Json),
        ("number", "1e999", Json),
        ("number", "[", Json),
    ] {
        let mut f = file(t, "from \"./data.json\"");
        observe(&f);
        load(&mut f, format, v);
        observe(&f);
        let span = f.data_decls()[0].span;
        f.names.vnext_mut().refinements.push(ScalarRefinement {
            span,
            target: RefinementTarget::Data {
                name: "item".into(),
            },
            kind: if t == "number" {
                RefinementKind::Range { min: 1., max: 2. }
            } else {
                RefinementKind::NonEmpty
            },
        });
        observe(&f)
    }
}
