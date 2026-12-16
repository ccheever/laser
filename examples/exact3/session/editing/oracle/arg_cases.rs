use contract_syntax::VisitSpans;
use crate::site_sources::Sources;
use exact_session::edit::Refusal;
use exact_session_host::StyleChange;
use std::ops::Range;
include!("arg_input.rs");
include!("arg_helpers.rs");
#[cfg(not(adapted))]
include!("stock_arg.rs");
#[cfg(adapted)]
include!("arg_projection.rs");

fn argument_case(source: &str, property: &str, change: Option<&str>, expect: Option<&str>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.contract");
    std::fs::write(&path, source).unwrap();
    let path = path.canonicalize().unwrap();
    let graph = Sources::read(dir.path()).unwrap();
    let (plan, map) = contract::compile_path_mapped(&path).unwrap();
    let files = SourceFiles::from([(
        path.clone(),
        (source, contract_syntax::parse(source).unwrap()),
    )]);
    let compiled = Compiled {
        plan: &plan,
        map: &map,
    };
    let calls = Calls::new(&files, || {});
    let views = UseViews::new(&plan);
    let view = views
        .nodes()
        .find(|v| v.use_id.is_some() && v.test_id().as_deref() == Some("b"))
        .unwrap();
    let index = view.node.0 as usize;
    let call = view.use_id.unwrap();
    let value = change.map(StyleChange::Set).unwrap_or(StyleChange::Remove);
    let got = compiled.argument_edit(
        &graph,
        &files,
        &calls,
        (index, call),
        property,
        value,
        expect,
    );
    let result = match &got {
        Ok(Some((file, after, diff, at, cut))) => {
            assert_eq!(file, &path);
            serde_json::json!([1, after, diff, at.line, at.col, cut.start, cut.end])
        }
        Ok(None) => serde_json::json!([0]),
        Err(why) => {
            let diag = why.diagnostic();
            serde_json::json!([
                2,
                why.message(),
                diag.id,
                diag.range.as_ref().map(|r| [r.start, r.end])
            ])
        }
    };
    let (_, (head, _)) = map.component_use(call).unwrap();
    let (_, args) = calls.get(&path, head).unwrap();
    let (_, (binding, _)) = map.node(index).unwrap();
    let (attributes, records, attr_names) = edit_attrs(&files[&path].1);
    let selected = attributes.iter().enumerate().find(|(i, a)| {
        records[7 * i] == binding.line
            && records[7 * i + 1] == binding.col
            && a.written
            && a.name == property
    });
    let rows = if property == "testId" {
        &[][..]
    } else {
        let Some(contract_lower::tags::AttrTarget::Styles(rows)) =
            contract_lower::style_names::lookup(property)
        else {
            panic!("{property}")
        };
        rows
    };
    let mut fields = Vec::<u32>::new();
    if let Some((_, attr)) = selected {
        fields.extend([attr.span.line, attr.span.col]);
        fields.extend(edit_tags(&attr.value));
        fields.extend(rows.iter().map(|row| row.bit()));
    }
    let (origins, names) = edit_origin(&map, index, rows);
    let (p, bytes) = edit_views(&plan);
    let written = plan
        .bindings
        .iter()
        .map(|b| u8::from(b.written))
        .collect::<Vec<_>>();
    let (props, labels) = edit_props(args);
    let texts = args
        .iter()
        .map(|arg| match &arg.value {
            Expr::Str(s, _) => s.as_str(),
            _ => "",
        })
        .collect::<Vec<_>>();
    let typed = change.map(|x| {
        if property == "testId" {
            x.to_owned()
        } else {
            literal(property, rows, x).unwrap()
        }
    });
    let cuts = args
        .iter()
        .map(|arg| {
            files[&path]
                .1
                .names
                .expression(&arg.value)
                .map(|(start, end)| {
                    let span = byte_range(source, start, end);
                    [span.start, span.end]
                })
        })
        .collect::<Vec<_>>();
    println!(
        "{}",
        serde_json::json!([
            "arg",
            source,
            property,
            change,
            expect,
            p,
            bytes,
            index,
            call.0,
            binding.line,
            binding.col,
            records,
            attr_names,
            selected.map(|(i, _)| i + 1),
            fields,
            origins,
            names,
            written,
            props,
            labels,
            texts,
            edit_theme(&plan),
            typed,
            cuts,
            result
        ])
    );
}

#[cfg(adapted)]
mod original_spelling {
    use super::*;
    include!("stock_spelling.rs");
    pub(super) fn check(name: &str, text: &str, cut: Range<usize>) -> Refusal {
        expectation_refusal(name, text, cut)
    }
}

#[cfg(adapted)]
pub fn generated_spellings() -> usize {
    let parts = [
        "",
        "a",
        "\u{301}",
        "\0",
        "\u{7f}",
        "\u{feff}",
        "\u{1b}",
        "\u{10ffff}",
        "\u{85}",
        "\u{200d}",
        "\u{2028}",
        "\n",
        "\t",
        "\r\n",
        "\u{8}",
        "\u{c}",
        "\\",
        "\"",
        "'",
        "Ω",
        "🌱",
        "value",
        "\u{ad}",
    ];
    let mut seed = 0x5ca7a44d1u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) as usize
    };
    let mut count = 0;
    for _ in 0..1_000_000 {
        let file = parts[next() % parts.len()];
        let prefix = parts[next() % parts.len()];
        let mut literal = String::new();
        for _ in 0..next() % 15 {
            literal.push_str(parts[next() % parts.len()]);
        }
        let source = format!("{prefix}{literal}{}", parts[next() % parts.len()]);
        let cut = prefix.len()..prefix.len() + literal.len();
        let wanted = original_spelling::check(file, &source, cut.clone());
        assert_eq!(
            expectation_refusal(file, &source, cut.clone()),
            wanted,
            "{file:?} {source:?} {cut:?}"
        );
        let other = if next() % 3 == 0 {
            parts[next() % parts.len()]
        } else {
            &literal
        };
        let required = next() % 4 != 0;
        let got = k::ses_edit_expected(
            source.as_bytes(),
            other.as_bytes(),
            cut.start as u32,
            cut.end as u32,
            required,
        )
        .unwrap();
        assert_eq!(
            got,
            !required || other == literal,
            "{source:?} {cut:?} {other:?}"
        );
        let arg = edit_arg_text(|out| {
            k::ses_edit_argument_value(b"testId", literal.as_bytes(), b"", &[], &[], 4, 0, out)
                .unwrap()
        })
        .unwrap();
        assert_eq!(
            arg,
            serde_json::Value::String(literal.clone()).to_string(),
            "{literal:?}"
        );
        count += 1;
    }
    count
}
