// Additional experiment on the same live Notes app after the stock
// walk reports its first failure. Keep the original result visible.
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

#[path = "notes.rs"]
mod walk;
static CALLS: Mutex<Vec<(Vec<String>, Value)>> = Mutex::new(Vec::new());

fn exact(app: &Path, words: &[&str]) -> Result<Value, String> {
    let output = Command::new(std::env::var_os("SES_CLI_BINARY").unwrap())
        .args(words)
        .arg("--json")
        .current_dir(app)
        .output()
        .map_err(|e| e.to_string())?;
    let answer: Value = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    let args = words.iter().map(|s| s.to_string()).collect();
    CALLS.lock().unwrap().push((args, answer.clone()));
    Ok(answer)
}

fn main() {
    let folder = std::env::args_os().nth(1).unwrap();
    let app = Path::new(&folder);
    let dir = exact_session::default_dir(app).unwrap();
    let original = walk::walk(app, None);
    let failure = original.as_ref().unwrap_err();
    assert_eq!(failure.0, "lookup what is not mounted");
    let e: Value = serde_json::from_str(&failure.1).unwrap();
    assert_eq!(e["findings"][0]["id"], "session.no-target");
    let prefix = std::mem::take(&mut *CALLS.lock().unwrap());
    assert_eq!(prefix.len(), 34);
    let get = |verb: &str, turn: u64| {
        let row = prefix
            .iter()
            .find(|(args, e)| {
                args[0] == verb
                    && e["result"]["checkpoint"]
                        .as_str()
                        .and_then(exact_session::api::parse_checkpoint)
                        .map(|c| c.0)
                        == Some(turn)
            })
            .unwrap();
        &row.1["result"]
    };
    let checkpoint = |v: &Value| v["checkpoint"].as_str().unwrap().to_string();
    let tail = walk::continuation(
        app,
        checkpoint(get("press", 6)),
        checkpoint(get("press", 9)),
        checkpoint(get("inspect", 13)),
        get("show", 6)["texts"].clone(),
        walk::asked(&get("requests", 6)["outstanding"]),
    );
    let closed = walk::close(app, &dir, &[]);
    let mut rows = vec![];
    for (args, answer) in CALLS.lock().unwrap().iter() {
        let r = &answer["result"];
        let turn = r["checkpoint"]
            .as_str()
            .and_then(exact_session::api::parse_checkpoint)
            .map(|c| c.0);
        let mut words = args.clone();
        if words[0] == "reopen" {
            words[1] = words[1].split('.').next().unwrap().into();
        }
        rows.push(json!([
            words,
            answer["verdict"],
            turn,
            answer["findings"][0]["id"],
            r["url"],
            r["texts"],
            r["value"],
            r["diff"],
            r["closed"]
        ]));
    }
    println!(
        "{}",
        json!({"prefix":prefix.len(),"stopped":failure.0,"actions":rows,
        "continuation":tail,"close":closed})
    );
}
