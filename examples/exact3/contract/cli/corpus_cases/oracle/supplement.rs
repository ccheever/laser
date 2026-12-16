// The pinned flagship test aborts on a module declaration. Exercise each
// graph independently and record all the formatter inputs in that graph,
// including any after a refusal. Never synthesize a replacement document.
fn supplement(app: &str, entry: &str, collection: bool) {
    fn convert(src: &Path, dst: &Path) -> bool {
        std::fs::create_dir_all(dst).unwrap();
        let mut children = std::fs::read_dir(src).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        children.sort_by_key(|e| e.file_name());
        let mut complete = true;
        for child in children {
            let from = child.path();
            let name = child.file_name();
            let to = dst.join(&name);
            if from.is_dir() {
                if name != "target" && name != "dist" && name != ".git" {
                    complete &= convert(&from, &to);
                }
            } else if from.extension().is_some_and(|s| s == "contract") {
                match format_slate(&std::fs::read_to_string(&from).unwrap()) {
                    Ok(text) => std::fs::write(&to, text).unwrap(),
                    Err(e) => {
                        println!("unconverted\t{}\t{}", from.display(), e.id);
                        complete = false;
                    }
                }
            } else if from.is_file() {
                std::fs::copy(&from, &to).unwrap();
            }
        }
        complete
    }
    let code = |path: &Path| {
        if collection {
            crate::entry::compile_path_collection_mapped(path).map(|p| p.envelope)
        } else {
            crate::entry::compile_path(path).map(|p| p.encode())
        }
    };
    let src = root().join(app);
    let dst = std::env::temp_dir().join(format!("probe-{}", std::process::id()));
    std::fs::create_dir(&dst).unwrap();
    let before = code(&src.join(entry));
    if convert(&src, &dst) {
        let after = code(&dst.join(entry));
        assert_eq!(before.unwrap(), after.unwrap(), "divergent {app}");
    }
    std::fs::remove_dir_all(&dst).unwrap();
}
