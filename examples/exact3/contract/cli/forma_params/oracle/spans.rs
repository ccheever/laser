use contract::forma_uses;
use serde_json::json;
use std::io::Write;
use std::path::Path;

pub fn capture(dir: &Path) {
    let mut f = std::fs::File::create("spans.tsv").unwrap();
    let d = std::env::current_dir().unwrap().join("shown-root");
    std::fs::create_dir_all(d.join("app")).unwrap();
    std::fs::create_dir_all(d.join("pkg/sub")).unwrap();
    std::fs::write(d.join("pkg/package.json"), r#"{"name":"@scope/package"}"#).unwrap();
    for (kind, input, prefix, path) in [
        (0, "", "", Path::new("").to_owned()),
        (0, r"here\file", "", Path::new(r"here\file").to_owned()),
        (0, r"missing\file", "", d.join(r"app/missing\file")),
        (
            1,
            r"sub/missing\file",
            "@scope/package",
            d.join(r"pkg/sub/missing\file"),
        ),
        (2, r"unknown\file", "", d.join(r"unknown\file")),
    ] {
        let y = forma_uses::shown(&path, &d.join("app"));
        writeln!(f, "path\t{kind}\t{input}\t{prefix}\t={y}").unwrap();
    }
    let mut nodes = vec![];
    for (file, line, col, attr) in [
        ("a", 900, 4u64, "transition-delay"),
        ("b", 900, 1, "transition-delay"),
        ("a", 901, 3, "transition-delay"),
        ("a", 900, 1, "transition-ease"),
        ("a", 900, 4294967297, "transition-delay"),
        ("a", 900, 4, "transition-delay"),
    ] {
        let binding = json!({"attr":attr,"at":{"file":file,"line":line,"col":col}});
        nodes.push(json!({"bindings":[binding,binding]}));
    }
    let map = json!({"nodes":nodes});
    for col in [0, 1, 3, 4, 5, 4294967296, 4294967297, u64::MAX] {
        let lit = json!({"file":"a","line":900,"col":col,"row":"transition_delay"});
        let hits =
            forma_uses::motion_instances(&dir.join("app.contract"), vec![lit], &map).unwrap();
        let ids = hits
            .iter()
            .filter_map(|h| h["site"].as_u64())
            .map(|i| i.to_string())
            .collect::<Vec<_>>();
        writeln!(f, "style\t{col}\t={}", ids.join(",")).unwrap();
    }
}
