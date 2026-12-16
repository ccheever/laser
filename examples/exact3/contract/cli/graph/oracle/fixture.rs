use std::fs;
use std::path::Path;
fn main() {
    let dir = Path::new("case-files");
    fs::create_dir_all(dir).unwrap();
    let root = dir.join("app.contract");
    for (i, line) in include_str!("inputs.jsonl").lines().enumerate() {
        let (name, text, manifest, digest): (String, String, Option<String>, String) =
            serde_json::from_str(line).unwrap();
        assert_eq!(contract::plan_digest(text.as_bytes()), digest);
        fs::write(&root, &text).unwrap();
        let m = dir.join("app.json");
        if let Some(bytes) = manifest {
            fs::write(&m, bytes).unwrap()
        } else if m.exists() {
            fs::remove_file(&m).unwrap()
        }
        let g = contract::source_graph(&root);
        assert_eq!(g.sources[0].path, root.canonicalize().unwrap());
        let errors = g.errors.iter().map(|e| e.id.as_str()).collect::<Vec<_>>();
        println!(
            "{i}\t{name}\t{}\t{}\t{}\t{}\t{}\t{}",
            g.sources.len(),
            g.consulted.len(),
            g.packages.len(),
            g.owners.len(),
            errors.join(","),
            contract::code_beside(&root)
        );
    }
}
