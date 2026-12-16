// The extracted reference methods use their actual Rust fields. No source
// decoding happens here. The synthetic owner supplies a parsed component.
use contract::CompileError;
use contract_syntax::{scope::STATUS_CALLS, Attr, Component, Expr, File, Hidden, Span, TypeExpr};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
#[path = "abi/symbols.rs"]
mod cli_k;
mod elements;
struct Resolver<'a> {
    graph: Graph,
    component: Option<&'a Component>,
}
mod sources {
    use super::Span;
    pub struct Sources(pub Vec<std::path::PathBuf>);
    impl Sources {
        pub fn path(&self, s: Span) -> &std::path::Path {
            &self.0[s.source_id as usize]
        }
        pub fn paths(&self) -> &[std::path::PathBuf] {
            &self.0
        }
    }
}
use sources::Sources;
include!("graph.rs");
include!("reference.rs");

fn compare(call: fn(&[u8], &mut [u8]) -> Result<i64, cli_k::LaserError>, p: &[u8], answer: &[u8]) {
    let mut dst = [0; 4096];
    let n = call(p, &mut dst).unwrap_or_else(|e|panic!("input {p:?}, binding {e:?}"));
    assert!(
        n == answer.len() as i64 && &dst[..n as usize] == answer,
        "input {p:?}, got {n}, expected {answer:?}"
    );
}

fn main() {
    let mut file = contract_syntax::parse(
        "component App\n  state on = true\n  action flip\n    on = !on\n  view\n    text \"ok\"\n",
    )
    .unwrap();
    let mut seed = 0x381624aau32;
    let mut count = 0;
    let mut r = Resolver {
        component: None,
        graph: Graph::default(),
    };
    let kinds = [
        "local",
        "parameter",
        "id",
        "field",
        "provide",
        "testId",
        "action",
        "shape",
    ];
    for _ in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = seed;
        let text = format!(
            "{}{}{}",
            char::from((n >> 24) as u8),
            n % 65536,
            ["a", "é", "中", "🪐", "$", "\\", "\n", "\""][n as usize % 8]
        );
        let at = Span::at(n, n / 2, n, 0);
        let site = Span::at(n.wrapping_add(1), 1, 3, 0);
        let path = if n & 1 == 0 {
            "one.json"
        } else {
            "two.contract"
        };
        let sources = Sources(vec![path.into(), path.into(), text.clone().into()]);
        r.graph = Graph {
            editor: true,
            ..Default::default()
        };
        let attr = Attr {
            name: "label".into(),
            span: if n & 4 == 0 { at } else { site },
            written: n & 8 == 0,
            value: Expr::Str(text.clone(), site),
        };
        for _ in 0..1 + (n & 1) {
            r.raw_element("input", at, std::slice::from_ref(&attr));
            r.element("input", at, std::slice::from_ref(&attr));
        }
        let el = r.graph.element_packet(&sources).finish();
        let mut bytes = Vec::new();
        elements::write(&mut bytes, &sources, &r.graph.elements);
        compare(cli_k::cli_symbol_elements, &el, &bytes);
        let kind = kinds[(n as usize >> 4) % 8];
        let component = (n & 128 == 0).then(|| "App".to_string());
        r.graph.definitions.push(Definition {
            name: text.clone(),
            kind,
            span: at,
            owner: None,
            component: component.clone(),
            writes: (n & 256 == 0).then(|| vec![text.clone()]),
            ty: (n & 512 == 0).then(|| "number".into()),
        });
        r.graph.references.push(Reference { to: 0, span: site });
        let name = match n % 3 {
            0 => Some("none"),
            1 => Some(text.as_str()),
            _ => None,
        };
        let p = r.graph.packet(&sources, name, &[], &el).finish();
        for editor in [false, true] {
            r.graph.editor = editor;
            let answer = r.graph.json(&sources, name, &[]);
            compare(
                if editor {
                    cli_k::cli_editor_symbols_json
                } else {
                    cli_k::cli_symbols_json
                },
                &p,
                answer.as_bytes(),
            );
        }
        let shadow = Shadow {
            name: text.clone(),
            component,
            site: Some(n % 3),
        };
        let d = &r.graph.definitions[0];
        let p = hide_packet(&shadow, site, d).finish();
        compare(
            cli_k::cli_symbol_hides,
            &p,
            if shadow.hides(site, d) { b"1" } else { b"0" },
        );
        let mut sh = contract_types::Shapes::default();
        sh.map.insert(text.clone(), vec![]);
        let editor = n & 2 == 0;
        let aliases = aliases(&sh, editor);
        let answer = format!(
            "{}\n",
            aliases.get(&text).map(String::as_str).unwrap_or_default()
        );
        compare(
            cli_k::cli_symbol_aliases,
            &alias_packet(&sh, editor).finish(),
            answer.as_bytes(),
        );
        let names = editor.then(|| vec![text.clone()]);
        let args = [text.clone()];
        let p = signature_packet(&names, &args, "void").finish();
        compare(
            cli_k::cli_symbol_signature,
            &p,
            signature(names, &args, "void").as_bytes(),
        );
        let action = format!("a{n}");
        file.components[0].actions[0].name = action.clone();
        let c = &file.components[0];
        let miss = format!("b{n}");
        let locals = if n & 64 == 0 {
            vec![action.as_str()]
        } else {
            vec![]
        };
        let expected = suggestion(&file, c, &miss, &locals, editor, n & 4 == 0).unwrap_or_default();
        let p = hint_packet(&file, c, &miss, &locals, editor, n & 4 == 0).finish();
        compare(cli_k::cli_symbol_hint, &p, expected.as_bytes());
        let h = Hidden {
            name: text.clone(),
            kind: "state".into(),
            component: Some(if editor { "App".into() } else { text }),
            lines: None,
        };
        let p = shadow_packet(&file, n, &h).finish();
        let selected = shadows(&file, &[(n, h)]);
        compare(
            cli_k::cli_symbol_shadows,
            &p,
            if selected.is_empty() { b"0" } else { b"1" },
        );
        let mut seen = BTreeSet::new();
        let mask: String = sources
            .paths()
            .iter()
            .map(|p| {
                if !seen.insert(p) || p.extension().is_some_and(|e| e == "json") {
                    '0'
                } else {
                    '1'
                }
            })
            .collect();
        compare(
            cli_k::cli_symbol_file_by_file,
            &source_packet(&sources).finish(),
            mask.as_bytes(),
        );
        let mut positions = Pack::default();
        positions.span(at);
        positions.word(3);
        let rows = [
            site,
            Span::at(n, n / 2 + 1, 0, 0),
            Span::at(n, n / 2, 0, n % 2),
        ];
        for s in rows {
            positions.span(s)
        }
        let expected = rows
            .iter()
            .enumerate()
            .filter(|(_, s)| s.source_id == at.source_id && (s.line, s.col) <= (at.line, at.col))
            .map(|(i, s)| ((s.line, s.col), i))
            .max()
            .map(|(_, i)| i.to_string())
            .unwrap_or_default();
        compare(
            cli_k::cli_symbol_declared,
            &positions.finish(),
            expected.as_bytes(),
        );
        count += 1;
    }
    println!("{count}");
}
