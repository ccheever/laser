//! CLI surface for the shared tile schedule engine.
use crate::output::{Output, record};
use laser_tile::tune::{self, SearchOptions, SearchSpace};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Command {
    pub args: Vec<String>,
}

pub(crate) fn parse(args: &[&str]) -> Result<Command, String> {
    // Validate syntax before any file/device effects. Numeric/domain validation
    // also runs in the shared API, including its mandatory three epochs.
    options(args)?;
    Ok(Command {
        args: args.iter().map(|s| s.to_string()).collect(),
    })
}

enum Action {
    Search {
        source: PathBuf,
        space: SearchSpace,
        options: SearchOptions,
        output: PathBuf,
    },
    Replay(PathBuf),
}
fn options(args: &[&str]) -> Result<Action, String> {
    const USAGE: &str = "use laser tile tune FILE --param NAME=V ... --search NAME=v1,v2,... [--epochs N] [--runs N] [--instability FRACTION] --out schedule.json; or laser tile run --schedule schedule.json";
    if let ["run", "--schedule", path] = args {
        return Ok(Action::Replay((*path).into()));
    }
    let ["tune", source, rest @ ..] = args else {
        return Err(USAGE.into());
    };
    if source.starts_with('-') {
        return Err(USAGE.into());
    }
    let mut space = SearchSpace::default();
    let mut options = SearchOptions::default();
    let mut output = None;
    let mut seen = std::collections::BTreeSet::new();
    let mut i = 0;
    while i < rest.len() {
        let flag = rest[i];
        let value = *rest.get(i + 1).ok_or(USAGE)?;
        match flag {
            "--param" | "--search" => {
                let (name, values) = value
                    .split_once('=')
                    .filter(|(n, v)| !n.is_empty() && !v.is_empty())
                    .ok_or(USAGE)?;
                if space.fixed.contains_key(name) || space.axes.iter().any(|(n, _)| n == name) {
                    return Err(format!("duplicate dimension {name}"));
                }
                if flag == "--param" {
                    space.fixed.insert(name.into(), values.into());
                } else {
                    space
                        .axes
                        .push((name.into(), values.split(',').map(str::to_string).collect()));
                }
            }
            "--epochs" | "--runs" | "--instability" | "--out" => {
                if !seen.insert(flag) {
                    return Err(format!("duplicate {flag}"));
                }
                match flag {
                    "--epochs" => options.epochs = value.parse().map_err(|_| USAGE)?,
                    "--runs" => options.runs = value.parse().map_err(|_| USAGE)?,
                    "--instability" => options.instability = value.parse().map_err(|_| USAGE)?,
                    _ => output = Some(PathBuf::from(value)),
                }
            }
            _ => return Err(USAGE.into()),
        }
        i += 2;
    }
    if !(3..=100).contains(&options.epochs)
        || !(20..=10000).contains(&options.runs)
        || !options.instability.is_finite()
        || options.instability < 0.0
    {
        return Err("tune requires 3..=100 epochs, 20..=10000 runs, and a finite nonnegative instability threshold".into());
    }
    space.enumerate().map_err(|e| e.to_string())?;
    Ok(Action::Search {
        source: (*source).into(),
        space,
        options,
        output: output.ok_or(USAGE)?,
    })
}

pub(crate) fn execute(command: Command, out: &mut Output<'_>) -> Result<i32, String> {
    let args = command.args.iter().map(String::as_str).collect::<Vec<_>>();
    let mut r = record("tile-tune", "schedule-v1");
    match options(&args)? {
        Action::Search {
            source,
            space,
            options,
            output,
        } => {
            let result =
                tune::search(&source, &space, &options, &output).map_err(|e| e.to_string())?;
            r.set("journal", result.journal.to_string_lossy().to_string());
            r.set("winner", result.winner);
            r.set("unofficial", true);
            r.set("machine", "Studio B, shared");
            if result.winner.is_none() {
                r.set("status", "no-stable-candidate");
                r.set(
                    "text",
                    "no stable eligible candidate; all evidence retained in the journal",
                );
                out.emit(r);
                return Ok(1);
            }
            r.set("status", "selected");
            r.set("schedule", output.to_string_lossy().to_string());
            r.set(
                "text",
                format!(
                    "selected candidate {}; schedule {}; journal {} (unofficial, Studio B shared)",
                    result.winner.unwrap(),
                    output.display(),
                    result.journal.display()
                ),
            );
        }
        Action::Replay(path) => {
            let replay = tune::replay(&path).map_err(|e| e.to_string())?;
            r.set("status", "agreement");
            r.set("replay", replay);
            r.set(
                "text",
                "exact schedule rechecked and device output revalidated; correctness run only",
            );
        }
    }
    out.emit(r);
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tuning_cli_rejects_undersampled_and_ambiguous_requests() {
        for args in [
            vec!["tune", "x", "--epochs", "1", "--out", "x.json"],
            vec!["tune", "x", "--runs", "1", "--out", "x.json"],
            vec![
                "tune", "x", "--param", "N=1", "--search", "N=2", "--out", "x.json",
            ],
            vec!["run", "--schedule", "x.json", "--threads", "64"],
            vec!["tune", "x", "--instability", "NaN", "--out", "x.json"],
        ] {
            assert!(parse(&args).is_err());
        }
        assert!(parse(&["run", "--schedule", "x.json"]).is_ok());
        assert!(parse(&["tune", "x", "--search", "THREADS=32,64", "--out", "x.json"]).is_ok());
    }
}
