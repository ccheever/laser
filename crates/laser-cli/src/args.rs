#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Help(Option<String>),
    Ghost(Box<Command>),
    Version,
    Tile(crate::tile::TileCommand),
    Audit(String, Option<String>),
    Lean(String, Option<String>, bool),
    Prove(String),
    Verify(String),
    VerifyFragment(String),
    Fragment(String, String, String, String, bool),
    Check(Vec<String>),
    CheckStubBodies(String),
    Run(String, String, Option<String>, Vec<std::ffi::OsString>),
    /// Path, name filter, and the native emitter when `--target native`.
    Test(String, Option<String>, Option<String>),
    /// Path, emitter, output directory.
    Build(String, String, Option<String>),
    Fmt(Vec<String>, bool),
    FmtPackage(String),
    Why(String),
    Query(String, String, usize),
    Session,
    Fixtures(Option<String>),
}
pub(crate) const HELP: &str = "laser tile check <file.tile> [--param NAME=VALUE ...]\nlaser tile emit <file.tile> --param NAME=VALUE ... [--threads N] [--matmul mpp|simdgroup|scalar] [--scalar]\nlaser tile run <file.tile> --param NAME=VALUE ... [--device] [--threads N] [--matmul mpp|simdgroup|scalar] [--scalar] [--input NAME=FILE] [--output NAME=FILE]\nlaser check <paths>\nlaser check --stub-bodies <file.lsr>\nlaser run <path> [--ghost] [--target pilot] [--records <path>] [-- <args>...]\nlaser test <path> [filter] [--ghost] [--target pilot|native] [--emitter c|rust]\nlaser build <path> --target native [--emitter c|rust] [--out <dir>]\nlaser lean [--shallow] <path> [-o <file.lean>]\nlaser prove <path>\nlaser audit <s3|s4homes|s4recipe|s4lite|s4v2|inline|promote|clean|tune|shape|dscan|layout|s6> [--check|--refresh]\nlaser verify <path> [--fragment]\nlaser fragment <pkg> --entry <fn> --contract lexer-v1 (-o <new-dir>|--check <snapshot-dir>)\nlaser fmt <paths> [--check]\nlaser fmt --package <file.lsr>\nlaser why <CODE>\nlaser query <symbols|type|effects|capabilities|storage|access> <subject>\nlaser query <interface|expand> <item-id|file:name>\nlaser query context <item-id|file:name> [--budget <tokens>]\nlaser query divergences\nlaser pilot --session\nlaser --version\nlaser --help\nOutput defaults to prose on a terminal and JSON lines in a pipe; --json overrides --human. JSON check/test reports end with a human summary on stderr. Run reserves stdout for the program; --json selects JSON stderr diagnostics.";
pub(crate) fn command_help(command: &str) -> Option<String> {
    let prefix = format!("laser {command} ");
    let lines = HELP
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .collect::<Vec<_>>();
    (!lines.is_empty()).then(|| lines.join("\n"))
}
pub(crate) fn parse_os(args: &[std::ffi::OsString]) -> Result<Command, String> {
    let end = args.iter().position(|a| a == "--").unwrap_or(args.len());
    let mut flags = args[..end]
        .iter()
        .map(|a| {
            a.to_str()
                .map(str::to_owned)
                .ok_or_else(|| "CLI arguments must be UTF-8".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if end < args.len() {
        flags.push("--".into());
    }
    let mut command = parse(&flags)?;
    if end < args.len() {
        let base = match &mut command {
            Command::Ghost(inner) => inner.as_mut(),
            other => other,
        };
        if let Command::Run(_, _, _, values) = base {
            *values = args[end + 1..].to_vec();
        }
    }
    Ok(command)
}

pub(crate) fn parse(args: &[String]) -> Result<Command, String> {
    if let Some(index) = args.iter().position(|a| a == "--") {
        let mut command = parse(&args[..index])?;
        let base = match &mut command {
            Command::Ghost(inner) => inner.as_mut(),
            other => other,
        };
        match base {
            Command::Run(_, _, _, program_args) => {
                *program_args = args[index + 1..].iter().map(Into::into).collect()
            }
            _ => return Err("-- arguments are supported by laser run only".into()),
        }
        return Ok(command);
    }
    if args.iter().any(|a| a == "--ghost") {
        if args.iter().filter(|a| a.as_str() == "--ghost").count() != 1 {
            return Err("duplicate --ghost".into());
        }
        let filtered = args
            .iter()
            .filter(|a| a.as_str() != "--ghost")
            .cloned()
            .collect::<Vec<_>>();
        let command = parse(&filtered)?;
        return match command {
            Command::Run(_, _, _, _) => Ok(Command::Ghost(Box::new(command))),
            Command::Test(_, _, _) => Ok(Command::Ghost(Box::new(command))),
            Command::Help(_) => Ok(command),
            _ => Err("--ghost is supported by Pilot run/test only".into()),
        };
    }
    let args = args
        .iter()
        .filter(|a| !matches!(a.as_str(), "--human" | "--json"))
        .map(String::as_str)
        .collect::<Vec<_>>();
    let Some((name, rest)) = args.split_first() else {
        return Err(HELP.into());
    };
    let usage = || format!("invalid arguments for `{name}`; use laser --help");
    let path = |s: &&str| !s.starts_with('-');
    if rest.contains(&"--help") && command_help(name).is_some() {
        return Ok(Command::Help(Some(name.to_string())));
    }
    Ok(match (*name, rest) {
        ("--help" | "help", []) => Command::Help(None),
        ("--version", []) => Command::Version,
        ("tile", values) => Command::Tile(crate::tile::parse(values)?),
        ("audit", [image]) => Command::Audit(image.to_string(), None),
        ("audit", [image, "--check"] | ["--check", image]) => {
            Command::Audit(image.to_string(), Some("--check".into()))
        }
        ("audit", [image, "--refresh"] | ["--refresh", image]) => {
            Command::Audit(image.to_string(), Some("--refresh".into()))
        }
        ("check", ["--stub-bodies", file] | [file, "--stub-bodies"]) if !file.starts_with('-') => {
            Command::CheckStubBodies(file.to_string())
        }
        ("check", paths) if !paths.is_empty() && paths.iter().all(path) => {
            Command::Check(paths.iter().map(|s| s.to_string()).collect())
        }
        ("lean", [p]) if !p.starts_with('-') => Command::Lean(p.to_string(), None, false),
        ("lean", [p, "-o", dest]) if !p.starts_with('-') && !dest.starts_with('-') => {
            Command::Lean(p.to_string(), Some(dest.to_string()), false)
        }
        ("lean", ["--shallow", p] | [p, "--shallow"]) if !p.starts_with('-') => {
            Command::Lean(p.to_string(), None, true)
        }
        ("lean", ["--shallow", p, "-o", dest] | [p, "--shallow", "-o", dest])
            if !p.starts_with('-') && !dest.starts_with('-') =>
        {
            Command::Lean(p.to_string(), Some(dest.to_string()), true)
        }
        ("prove", [p]) if !p.starts_with('-') => Command::Prove(p.to_string()),
        ("verify", [p]) if !p.starts_with('-') => Command::Verify(p.to_string()),
        ("verify", [p, "--fragment"] | ["--fragment", p]) if !p.starts_with('-') => {
            Command::VerifyFragment(p.to_string())
        }
        ("fragment", values) => {
            let (mut pkg, mut entry, mut contract, mut destination) = (None, None, None, None);
            let mut check = false;
            let mut i = 0;
            while i < values.len() {
                let slot = match values[i] {
                    "--entry" => &mut entry,
                    "--contract" => &mut contract,
                    "-o" | "--check" => {
                        check = values[i] == "--check";
                        &mut destination
                    }
                    p if !p.starts_with('-') && pkg.is_none() => {
                        pkg = Some(p.to_owned());
                        i += 1;
                        continue;
                    }
                    _ => return Err(usage()),
                };
                let value = values
                    .get(i + 1)
                    .filter(|v| !v.starts_with('-'))
                    .ok_or_else(usage)?;
                if slot.replace(value.to_string()).is_some() {
                    return Err(usage());
                }
                i += 2;
            }
            Command::Fragment(
                pkg.ok_or_else(usage)?,
                entry.ok_or_else(usage)?,
                contract.ok_or_else(usage)?,
                destination.ok_or_else(usage)?,
                check,
            )
        }
        ("run", values) => {
            let mut path = None;
            let mut target = None;
            let mut records = None;
            let mut i = 0;
            while i < values.len() {
                match values[i] {
                    flag @ ("--target" | "--records") => {
                        let value = values
                            .get(i + 1)
                            .filter(|v| !v.starts_with('-'))
                            .ok_or_else(usage)?;
                        let slot = if flag == "--target" {
                            &mut target
                        } else {
                            &mut records
                        };
                        if slot.replace(value.to_string()).is_some() {
                            return Err(usage());
                        }
                        i += 2;
                    }
                    p if !p.starts_with('-') && path.is_none() => {
                        path = Some(p.to_string());
                        i += 1;
                    }
                    _ => return Err(usage()),
                }
            }
            Command::Run(
                path.ok_or_else(usage)?,
                target.unwrap_or_else(|| "pilot".into()),
                records,
                vec![],
            )
        }
        ("test" | "build", values) => {
            let mut positional = vec![];
            let (mut target, mut emitter, mut out) = (None, None, None);
            let mut i = 0;
            while i < values.len() {
                let slot = match values[i] {
                    "--target" => &mut target,
                    "--emitter" => &mut emitter,
                    "--out" if *name == "build" => &mut out,
                    p if !p.starts_with('-') => {
                        positional.push(p.to_string());
                        i += 1;
                        continue;
                    }
                    _ => return Err(usage()),
                };
                let value = values
                    .get(i + 1)
                    .filter(|v| !v.starts_with('-'))
                    .ok_or_else(usage)?;
                if slot.replace(value.to_string()).is_some() {
                    return Err(usage());
                }
                i += 2;
            }
            let native = match target.as_deref() {
                None | Some("pilot") if *name == "test" => None,
                Some("native") => Some(emitter.take().unwrap_or_else(|| "c".into())),
                _ => return Err(usage()),
            };
            if emitter.is_some() {
                return Err(usage());
            }
            let mut positional = positional.into_iter();
            let path = positional.next().ok_or_else(usage)?;
            let filter = positional.next();
            if positional.next().is_some() {
                return Err(usage());
            }
            match (*name, native) {
                ("test", native) => Command::Test(path, filter, native),
                (_, Some(emitter)) if filter.is_none() => Command::Build(path, emitter, out),
                _ => return Err(usage()),
            }
        }
        ("fmt", ["--package", p]) if !p.starts_with('-') => Command::FmtPackage(p.to_string()),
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
                kind @ ("symbols" | "type" | "effects" | "capabilities" | "storage" | "access"
                | "context" | "interface" | "expand"),
                subject,
            ],
        ) => Command::Query(kind.to_string(), subject.to_string(), 4000),
        ("query", ["divergences"]) => Command::Query("divergences".into(), String::new(), 4000),
        ("query", ["context", subject, "--budget", budget]) => {
            let budget = budget.parse::<usize>().map_err(|_| usage())?;
            Command::Query("context".into(), subject.to_string(), budget)
        }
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
        let parsed = |args: &[&str]| parse(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(
            parsed(&["test", "p", "f", "--target", "native", "--emitter", "rust"]).unwrap(),
            Command::Test("p".into(), Some("f".into()), Some("rust".into()))
        );
        assert_eq!(
            parsed(&["test", "p", "--target", "pilot"]).unwrap(),
            Command::Test("p".into(), None, None)
        );
        assert_eq!(
            parsed(&["build", "p", "--target", "native", "--out", "o"]).unwrap(),
            Command::Build("p".into(), "c".into(), Some("o".into()))
        );
        for args in [
            &["build", "p"][..],
            &["test", "p", "--emitter", "c"],
            &["test", "p", "--out", "o"],
            &["build", "p", "--target", "pilot"],
        ] {
            assert!(parsed(args).is_err(), "{args:?}");
        }
    }
}

impl Command {
    pub(crate) fn base(&self) -> &Command {
        match self {
            Command::Ghost(inner) => inner.base(),
            command => command,
        }
    }
}
