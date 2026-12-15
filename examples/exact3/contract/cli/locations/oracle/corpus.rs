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
    let mut out = io::BufWriter::new(io::stdout().lock());
    for relative in paths {
        frame(&mut out, "file", relative.to_str().unwrap().as_bytes());
        let path = std::env::current_dir().unwrap().join(relative);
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
        frame(&mut out, "map", map.json(&bytes).as_bytes());
        result(
            &mut out,
            "declarations",
            map.declarations_json().map(String::into_bytes),
        );
        result(&mut out, "development", map.development_table(&bytes, root));
        result(&mut out, "verification", map.verification_table(&bytes));
        result(&mut out, "selection", map.selection_table(&bytes, root));
        let rows = (0..plan.nodes.len())
            .map(|node| map.style_rows(node).map(|r| r as u32).collect::<Vec<_>>())
            .collect::<Vec<_>>();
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
