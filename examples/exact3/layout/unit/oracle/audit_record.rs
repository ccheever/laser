// Appended to an instrumented scratch copy. Preserve the test functions
// and intercept calls at the helpers that own their inputs and results.
fn capture(op: &str, input: &str, answer: &str) {
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(env::var("AUDIT_LOG").unwrap())
        .unwrap();
    for field in [op, input, answer] {
        f.write_all(&(field.len() as u32).to_le_bytes()).unwrap();
        f.write_all(field.as_bytes()).unwrap();
    }
}
fn declared(src: &str, names: &BTreeSet<String>) -> (Vec<(usize, String, Kind)>, Vec<String>) {
    let result = original_declared(src, names);
    let mut answer = String::new();
    for (line, item, kind) in &result.0 {
        answer.push_str(&format!("{line} {item} {}\n", kind.name()));
    }
    for name in &result.1 {
        answer.push_str(&format!("{name}\n"));
    }
    if !disk() || src == include_str!("../examples/seeded_float_sum.rs") {
        capture("declared", src, &answer);
    }
    result
}
fn gate_tests_reading_the_workspace(src: &str) -> Vec<&str> {
    let names = original_gate_tests_reading_the_workspace(src);
    capture("gate", src, &names.concat());
    names
}
fn table(src: &str) -> Result<Table, String> {
    let t = original_table(src);
    let mut answer = String::new();
    if let Ok(t) = &t {
        answer.push_str("ok");
        for (name, reason) in &t.outside {
            answer.push_str(&format!("{name}={reason}\n"));
        }
    }
    capture("table", src, &answer);
    t
}
fn mentions_float(ty: &str) -> bool {
    let yes = original_mentions_float(ty);
    if !disk() {
        capture("mentions", ty, if yes { "1" } else { "0" });
    }
    yes
}
fn typed_sites(dump: impl Iterator<Item = String>) -> Vec<Site> {
    let text = dump.collect::<Vec<_>>().join("\n");
    let sites = original_typed_sites(text.lines().map(str::to_string));
    let groups = by_item(&sites, &["layout/unit/examples".into()]);
    let mut answer = String::new();
    for ((file, item), counts) in groups {
        answer.push_str(&format!("{file} {item} {}\n", spelled(&counts)));
    }
    capture("typed", &text, &answer);
    sites
}
fn verdict(
    observed: &BTreeMap<(String, String), Counts>,
    table: &Table,
    compiled: bool,
) -> Vec<String> {
    let result = original_verdict(observed, table, compiled);
    let mut input = String::new();
    for (path, entry) in &table.files {
        input.push_str(&format!(
            "[{path:?}]\nclass = {:?}\nreason = \"r\"\n",
            entry.class
        ));
        for (name, counts) in &entry.items {
            input.push_str(&format!("{name:?} = \"{}\"\n", spelled(counts)));
        }
    }
    input.push('\0');
    let mut previous = "";
    for ((file, item), counts) in observed {
        if previous != file {
            input.push_str(&format!("[{file:?}]\nclass = \"style\"\nreason = \"r\"\n"));
            previous = file;
        }
        input.push_str(&format!("{item:?} = \"{}\"\n", spelled(counts)));
    }
    let answer = result
        .iter()
        .map(|line| format!("{line}\n"))
        .collect::<String>();
    capture(
        if compiled { "compiled" } else { "verdict" },
        &input,
        &answer,
    );
    result
}

// Capture the workspace verdict inputs from the same compiler dumps used
// by the native run. Keep the raw 212 MiB solver dumps on the native path.
fn disk() -> bool {
    std::thread::current().name() == Some("record_host_inputs")
}
#[test]
fn record_host_inputs() {
    let d = PathBuf::from(env::var("AUDIT_LOG").unwrap())
        .parent()
        .unwrap()
        .to_owned();
    let root = d.join("workspace");
    let t = table(TABLE).unwrap();
    let mut inventory = String::new();
    for (dir, _) in SOLVERS {
        inventory.push_str(&format!("*\0{dir}\0"));
    }
    for group in ["layout", "text"] {
        let mut paths = fs::read_dir(root.join(group))
            .unwrap()
            .map(|x| x.unwrap().path())
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            if path.join("Cargo.toml").is_file() {
                inventory.push_str(&format!(
                    "+\0{}\0",
                    path.strip_prefix(&root).unwrap().display()
                ));
            }
        }
    }
    for (text, subjects) in [("", &Table::default()), (TABLE, &t)] {
        let output = uncovered(&root, subjects)
            .iter()
            .map(|s| format!("{s}\n"))
            .collect::<String>();
        capture("inventory", &format!("{text}\0{inventory}"), &output);
    }
    let examples = ["layout/unit/examples".to_string()];
    let mut seed = declared_sites(&root, &examples);
    let dump = fs::read_to_string(d.join("seeded_float_sum.dump")).unwrap();
    seed.extend(typed_sites(dump.lines().map(str::to_owned)));
    verdict(&by_item(&seed, &examples), &t, true);

    let dirs = sources(&SOLVERS);
    let mut sites = declared_sites(&root, &dirs);
    for (_, pkg) in SOLVERS {
        let f = fs::File::open(d.join(format!("{pkg}.dump"))).unwrap();
        sites.extend(original_typed_sites(
            BufReader::new(f).lines().map(Result::unwrap),
        ));
    }
    verdict(&by_item(&sites, &dirs), &t, true);
}
