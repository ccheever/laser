#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Help,
    Version,
    Check(Vec<String>),
    Run(String, String),
    Test(String, Option<String>),
    Fmt(Vec<String>, bool),
    Why(String),
    Query(String, String),
    Session,
    Fixtures(Option<String>),
}
pub(crate) const HELP: &str = "laser check <paths>\nlaser run <path> [--target pilot]\nlaser test <path> [filter]\nlaser fmt <paths> [--check]\nlaser why <CODE>\nlaser query <symbols|type|effects|capabilities> <subject>\nlaser pilot --session\nlaser --version\nlaser --help\nAdd --human for prose; the default is JSON lines.";
pub(crate) fn parse(args: &[String]) -> Result<Command, String> {
    let args = args
        .iter()
        .filter(|a| a.as_str() != "--human")
        .map(String::as_str)
        .collect::<Vec<_>>();
    let Some((name, rest)) = args.split_first() else {
        return Err(HELP.into());
    };
    let usage = || format!("invalid arguments for `{name}`; use laser --help");
    let path = |s: &&str| !s.starts_with('-');
    Ok(match (*name, rest) {
        ("--help" | "help", []) => Command::Help,
        ("--version", []) => Command::Version,
        ("check", paths) if !paths.is_empty() && paths.iter().all(path) => {
            Command::Check(paths.iter().map(|s| s.to_string()).collect())
        }
        ("run", [p]) if !p.starts_with('-') => Command::Run(p.to_string(), "pilot".into()),
        ("run", [p, "--target", target]) if !p.starts_with('-') && !target.starts_with('-') => {
            Command::Run(p.to_string(), target.to_string())
        }
        ("test", [p]) if !p.starts_with('-') => Command::Test(p.to_string(), None),
        ("test", [p, filter]) if !p.starts_with('-') && !filter.starts_with('-') => {
            Command::Test(p.to_string(), Some(filter.to_string()))
        }
        ("fmt", values) => {
            let check = values.contains(&"--check");
            if values.iter().filter(|v| **v == "--check").count() > 1 {
                return Err(usage());
            }
            let paths = values
                .iter()
                .filter(|v| **v != "--check")
                .copied()
                .collect::<Vec<_>>();
            if paths.is_empty() || !paths.iter().all(path) {
                return Err(usage());
            }
            Command::Fmt(paths.iter().map(|s| s.to_string()).collect(), check)
        }
        ("why", [code]) => Command::Why(code.to_string()),
        (
            "query",
            [
                kind @ ("symbols" | "type" | "effects" | "capabilities"),
                subject,
            ],
        ) => Command::Query(kind.to_string(), subject.to_string()),
        ("pilot", ["--session"]) => Command::Session,
        ("--list-fixtures", []) => Command::Fixtures(None),
        ("--list-fixtures", [p]) if !p.starts_with('-') => Command::Fixtures(Some(p.to_string())),
        _ => return Err(usage()),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_are_not_silently_ignored() {
        for args in [
            vec!["run", "a.lsr", "--bogus"],
            vec!["check"],
            vec!["fmt", "--check"],
            vec!["pilot"],
            vec!["query", "wrong", "a.lsr"],
        ] {
            assert!(parse(&args.into_iter().map(str::to_string).collect::<Vec<_>>()).is_err());
        }
        assert_eq!(
            parse(&["fmt".into(), "--check".into(), "a.lsr".into()]).unwrap(),
            Command::Fmt(vec!["a.lsr".into()], true)
        );
    }
}
