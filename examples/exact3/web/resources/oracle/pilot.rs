// Mutation preflight only. The full check also runs laser test on the
// unmodified replay. Evaluate the same K in the compiler's Pilot, stopping
// on the first failing test and never invoking a C compiler per edit.
use laser_ir::load_program_from_disk_with_std;
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::{env, fs, path::PathBuf, process};

fn main() {
    let mut args = env::args().skip(1);
    let work = PathBuf::from(args.next().unwrap());
    let tests = args.next().unwrap();
    let mut sources = fs::read_dir(".")
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "lsrk"))
        .collect::<Vec<_>>();
    sources.sort();
    sources.push("oracle/adapter/siblings.lsrk".into());
    let mut imports = String::new();
    let mut body = String::new();
    for file in sources {
        let content = fs::read_to_string(file).unwrap();
        for line in content.lines() {
            if line.starts_with("from ") {
                imports.push_str(&line.replace("\"walk.lsrk\"", "\"text.lsrk\""));
                imports.push('\n');
            } else {
                body.push_str(line);
                body.push('\n');
            }
        }
    }
    if let Some(old) = args.next() {
        assert!(body.contains(&old));
        body = body.replacen(&old, &args.next().unwrap(), 1);
    }
    let module = format!("trial{}", process::id());
    let root = work.join(format!("{module}.lsrk"));
    let cases = fs::read_to_string(work.join(tests)).unwrap();
    let expected = cases.matches("pub fn test_web_").count();
    fs::write(&root, imports + &body + &cases).unwrap();
    let graph = load_program_from_disk_with_std(&root, None);
    fs::remove_file(&root).unwrap();
    let graph = graph.unwrap();
    if graph.has_errors() {
        for m in &graph.modules {
            for d in &m.diagnostics {
                eprintln!("{} {}", d.code, d.message);
            }
        }
        process::exit(2)
    }
    let m = graph.modules.iter().find(|m| m.name == module).unwrap();
    let mut count = 0;
    for f in m
        .functions
        .iter()
        .filter(|f| f.name.starts_with("test_web_"))
    {
        let mut pilot = PilotState::new_program(m, &graph.modules, 200_000_000);
        let answer = pilot.eval_fn(&f.name, &mut []);
        if !matches!(answer, ExecOutcome::Return(Val::Bool(true))) {
            println!("refused {} {answer:?}", f.name);
            process::exit(1);
        }
        count += 1;
    }
    assert!(count > 0 && count == expected);
    println!("passed {count}");
}
