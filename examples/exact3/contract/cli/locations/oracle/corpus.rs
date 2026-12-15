// Expand the full portable map census from map_tests.rs. Write each
// result in its own frame so comparisons include order, bytes and errors.
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn files(dir: &Path, paths: &mut Vec<PathBuf>) {
    for item in std::fs::read_dir(dir).unwrap() {
        let p = item.unwrap().path();
        if p.is_dir() {
            files(&p, paths)
        } else if p.extension().is_some_and(|x| x == "contract") {
            paths.push(p)
        }
    }
}
fn frame(out: &mut impl Write, kind: &str, bytes: &[u8]) {
    writeln!(out, "{kind} {}", bytes.len()).unwrap();
    out.write_all(bytes).unwrap();
}
fn result(out: &mut impl Write, kind: &str, value: Result<Vec<u8>, String>) {
    match value {
        Ok(bytes) => frame(out, kind, &bytes),
        Err(error) => frame(out, &format!("{kind}-error"), error.as_bytes()),
    }
}
fn main() {
    let mut paths = vec![];
    for dir in ["apps", "contract/corpus", "contract/reference"] {
        files(Path::new(dir), &mut paths);
    }
    paths.sort();
    if let Some(file) = std::env::args_os().nth(1) {
        if file == "conditional" {
            paths = vec![PathBuf::from("../conditional/app.contract")];
        } else {
            paths.retain(|p| p.as_os_str() == file);
        }
        assert_eq!(paths.len(), 1);
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    for relative in paths {
        frame(&mut out, "file", relative.to_str().unwrap().as_bytes());
        let path = std::env::current_dir().unwrap().join(relative);
        if path.ends_with("apps/hello/app.contract") {
            use contract_lower::CaptureSites;
            let supplied = std::fs::read_to_string(&path)
                .unwrap()
                .replace("Hello", "Observed");
            for capture in [
                CaptureSites::None,
                CaptureSites::Mapped,
                CaptureSites::Selection,
            ] {
                let disk = contract::SourceMap::compile_path_capturing(&path, capture);
                let observed =
                    contract::SourceMap::compile_path_source_capturing(&path, &supplied, capture);
                let refused = contract::SourceMap::compile_path_source_capturing(
                    &path,
                    "component ?",
                    capture,
                );
                for run in [disk, observed, refused] {
                    match run {
                        Ok((plan, map)) => {
                            let bytes = plan.encode();
                            frame(&mut out, "capture", &bytes);
                            if let Some(map) = map {
                                frame(&mut out, "captured-map", map.json(&bytes).as_bytes())
                            }
                        }
                        Err(e) => frame(&mut out, "capture-error", format!("{e:?}").as_bytes()),
                    }
                }
            }
        }
        let (plan, map) = match contract::compile_path_mapped(&path) {
            Ok(pair) => pair,
            Err(e) if e.id == "lower-collection-port" => {
                let contract::PortCompiled::Collection(app) =
                    contract::compile_path_ported(&path).unwrap()
                else {
                    panic!("expected collection")
                };
                frame(&mut out, "collection", &[]);
                (app.plan.plan().clone(), app.map)
            }
            Err(e) => {
                frame(&mut out, "refused", e.id.as_bytes());
                continue;
            }
        };
        let bytes = plan.encode();
        let root = path.parent().unwrap();
        frame(&mut out, "plan", &bytes);
        for graph in [map.source_graph(), map.publication_graph()] {
            frame(&mut out, "graph", format!("{graph:?}").as_bytes());
        }
        for local in [false, true] {
            let published = map
                .publication_declarations(&plan, local, false)
                .map(|v| v.map(|p| (p.text, p.replay, p.widget_sources.map(|w| w.encode()))));
            frame(&mut out, "publication", format!("{published:?}").as_bytes());
        }
        if path.ends_with("apps/hello/app.contract") {
            let mut copy = map.clone();
            for from in [root.join("no-such-capture"), root.to_path_buf()] {
                let moved = copy.relocate_sources(&from, Path::new("/restored"));
                let paths = copy.compiled_sources().map(|(p, _)| p).collect::<Vec<_>>();
                let original = map.compiled_sources().map(|(p, _)| p).collect::<Vec<_>>();
                frame(
                    &mut out,
                    "relocated",
                    format!("{moved:?} {paths:?} {original:?}").as_bytes(),
                );
            }
        }
        let revision =
            contract::contract_revision([("entry", path.file_name().unwrap().to_str().unwrap())]);
        frame(
            &mut out,
            "identity",
            contract::contract_revision_label(&revision).as_bytes(),
        );
        if let Ok((app, full)) = contract::compile_path_mapped_with_omissions(&path, true) {
            frame(
                &mut out,
                "omitted",
                full.omitted_style_record_count().to_string().as_bytes(),
            );
            result(
                &mut out,
                "full-selection",
                full.selection_table(&app.encode(), root),
            );
        }
        frame(&mut out, "map", map.json(&bytes).as_bytes());
        result(
            &mut out,
            "declarations",
            map.declarations_json().map(String::into_bytes),
        );
        result(&mut out, "development", map.development_table(&bytes, root));
        result(&mut out, "verification", map.verification_table(&bytes));
        result(&mut out, "selection", map.selection_table(&bytes, root));
        if let Ok(packed) = map.development_table(&bytes, root) {
            let table = contract::SourceMap::read_development_table(&packed, &bytes).unwrap();
            let first = table.node_locations().next();
            if let Some((id, node)) = first {
                let at = table.nodes_at(&node.path, node.position[0], node.position[1]);
                frame(&mut out, "at", format!("{id} {at:?}").as_bytes());
            }
            let bad = contract::SourceMap::read_development_table(&packed[..10], &bytes);
            frame(&mut out, "truncated", bad.err().unwrap().as_bytes());
        }
        let rows = (0..plan.nodes.len())
            .map(|node| map.style_rows(node).map(|r| r as u32).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let authored = (0..plan.nodes.len())
            .flat_map(|node| map.style_rows(node).map(move |style| (node, style)))
            .map(|(node, style)| map.written_style(node, style).map(|w| (&w.name, w.span)))
            .collect::<Vec<_>>();
        frame(&mut out, "authored", format!("{authored:?}").as_bytes());
        frame(&mut out, "styles", format!("{rows:?}").as_bytes());
        let counts = (
            map.captures_callers(),
            map.component_use_count(),
            map.caller_record_count(),
            map.omitted_style_record_count(),
            map.selection_keys().collect::<Vec<_>>(),
        );
        frame(&mut out, "counts", format!("{counts:?}").as_bytes());
        let calls = map
            .component_locations()
            .map(|v| format!("{:?}", v.calls().collect::<Vec<_>>()).into_bytes());
        result(&mut out, "calls", calls);
        let costs = (map.component_costs(), map.component_code_costs(&plan));
        frame(&mut out, "costs", format!("{costs:?}").as_bytes());
    }
    out.flush().unwrap();
}
