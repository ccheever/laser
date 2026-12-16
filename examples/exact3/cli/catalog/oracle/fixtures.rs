// Harvest the parser inputs of the unmodified fixture test. The five
// special file forms also cross the diagnostic archive in harvest.rs.
use exact_diag::catalog::{FixtureFile, ENTRIES};
use serde_json::json;
use std::{fs, path::Path};
#[path = "../../parse/oracle/encode.rs"]
mod encode;

fn command(files: &[FixtureFile]) -> Option<String> {
    files.iter().find(|f| f.path == "command")
        .map(|f| String::from_utf8_lossy(f.bytes).trim().to_owned())
}

fn main() {
    let mut rows = vec![];
    let mut ids = vec![];
    let grammar = exact_cli::grammar();
    for entry in ENTRIES.iter().filter(|e| e.layer == "cli") {
        ids.push(entry.id.name);
        for (phase, files) in [("input",entry.input),("repaired",entry.repaired)] {
            let cwd = Path::new("fixtures").join(entry.id.name).join(phase);
            fs::create_dir_all(&cwd).unwrap();
            for file in files {
                let path = cwd.join(file.path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path,file.bytes).unwrap();
            }
            let lines = command(files).or_else(|| {
                if files.iter().any(|f| f.path == "missing-sdk") {
                    Some("exact build android --json".into())
                } else if files.iter().any(|f| f.path == "signing-unavailable") {
                    Some("exact build ios".into())
                } else {
                    None
                }
            });
            for line in lines.as_deref().unwrap_or_default().lines() {
                let args: Vec<_> = line.split_whitespace().skip(1).map(String::from).collect();
                let expected = encode::oracle(&grammar,&args,&cwd);
                let mut history=vec![];
                for pair in args.windows(2) {
                    if matches!(pair[0].as_str(),"--candidate"|"--recovery") {
                        history.push(u8::from(cwd.join(&pair[1]).is_file()));
                    }
                }
                rows.push(json!([entry.id.name,phase,args,history,expected]));
            }
        }
    }
    fs::write("fixtures.json",serde_json::to_vec(&json!([ids,rows])).unwrap()).unwrap();
}
