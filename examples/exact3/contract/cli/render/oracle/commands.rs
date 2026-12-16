use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use super::hex;

fn arguments(args: &[&str]) -> String {
    let mut packed = Vec::new();
    for arg in args {
        packed.extend(arg.as_bytes());
        packed.push(0);
    }
    hex(&packed)
}

pub trait Record {
    fn capture(&mut self, path: &Path) -> std::io::Result<Output>;
}

impl Record for Command {
    fn capture(&mut self, path: &Path) -> std::io::Result<Output> {
        let before = fs::read_to_string(path)?;
        let output = self.output()?;
        let saved = fs::read(path)?;
        let filename = path.file_name().unwrap().to_str().unwrap();
        let args: Vec<_> = self
            .get_args()
            .skip(1)
            .map(|s| {
                if s == path {
                    filename
                } else {
                    s.to_str().unwrap()
                }
            })
            .collect();
        let printed = contract::format_source_at(path, &before, false, |file| {
            contract_lower::check_collection_port(file).map_err(contract::CompileError::from)
        });
        // Only the ephemeral absolute prefix in the two headers varies.
        let stdout = std::str::from_utf8(&output.stdout)
            .unwrap()
            .replace(path.to_str().unwrap(), filename);
        println!(
            "fmt\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            arguments(&args),
            hex(filename.as_bytes()),
            hex(before.as_bytes()),
            hex(printed.as_deref().unwrap_or_default().as_bytes()),
            hex(stdout.as_bytes()),
            hex(&saved),
            printed.is_ok(),
            output.status.code().unwrap()
        );
        Ok(output)
    }
}

pub fn editor(dir: &Path, args: &[&str], stdin: Option<&str>, output: &Output) {
    let app = dir.join("app.contract");
    let row = dir.join("lib/row.contract");
    let input = stdin.unwrap_or_default();
    let status = output.status.code().unwrap();
    let mut session = contract::CompileSession::new();
    let mut target = 0;
    let mut errors = Vec::new();
    if status != 2 {
        let argv = args[1..].iter().map(|s| s.to_string()).collect::<Vec<_>>();
        if args[0] == "build" {
            let options = super::build::options(&argv).unwrap();
            if options.stdin {
                let path = dir.join(options.stdin_as.unwrap_or(options.input));
                target = if path == app {
                    1
                } else {
                    assert_eq!(path, row);
                    2
                };
                session.set_contract_overlay(&path, input);
            }
            if let Err(list) = session.compile_path_all(&app, false) {
                errors = list;
            }
        } else {
            let (use_input, name) = super::symbols(&argv);
            if use_input {
                target = 1;
                session.set_contract_overlay(&app, input);
            }
            if let Err(partial) = session.symbols_json(&app, name.as_deref()) {
                errors = partial.errors;
            }
        }
        assert_eq!(status, i32::from(!errors.is_empty()), "{args:?}");
    }
    let mut quotes = Vec::new();
    // Query the real session even on success. The first line beyond the
    // document distinguishes an exact overlay from a retained disk suffix.
    if status != 2 {
        for path in [&app, &row] {
            let disk = fs::read_to_string(path).unwrap();
            let limit = disk.lines().count().max(input.lines().count()) + 1;
            for line in 1..=limit {
                let mut error = contract::CompileError {
                    pass: "syntax",
                    id: "probe".into(),
                    message: String::new(),
                    file: Some(path.clone().into()),
                    span: Default::default(),
                    related: Box::new([]),
                };
                error.span.line = line as u32;
                error.span.col = 1;
                error.span.end_col = u32::MAX;
                quotes.push((path == &row, error));
            }
        }
        for error in errors {
            let imported = error.file.as_ref().unwrap().ends_with("row.contract");
            let quoted = session.excerpt(&error);
            assert!(!quoted.is_empty());
            if args[0] == "build" && !args.contains(&"--json") {
                assert!(
                    std::str::from_utf8(&output.stderr)
                        .unwrap()
                        .contains(&quoted)
                );
            }
            quotes.push((imported, error));
        }
    }
    let mut answers = Vec::new();
    for (imported, error) in quotes {
        let s = error.span;
        let text = session.excerpt(&error);
        for word in [
            u32::from(imported) + 2 * u32::from(error.id != "probe"),
            s.line,
            s.col,
            s.end_col,
            text.len() as u32,
        ] {
            answers.extend(word.to_le_bytes());
        }
        answers.extend(text.as_bytes());
    }
    println!(
        "editor\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        arguments(args),
        hex(&fs::read(app).unwrap()),
        hex(&fs::read(row).unwrap()),
        hex(input.as_bytes()),
        hex(&answers),
        target,
        status
    );
}
