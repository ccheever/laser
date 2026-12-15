use exact_apple_tool::{
    build::{self, Options},
    diag_cli, diag_envelope, diag_leaves, diag_usage,
    launch::Command,
    DiagEffects, Failure, Result,
};
use exact_op::Outcome;
use serde_json::Value;
use std::{path::Path, time::Instant};

enum AppTarget {
    Named(String),
    Path(String, std::path::PathBuf),
}
fn parse_app_target(raw: &str) -> Result<AppTarget> {
    let v = diag_cli(35, &[raw.into()]);
    if v[0] != "app" {
        return Err(diag_usage(&Value::Array(v)));
    }
    let name = v[1].as_str().unwrap().into();
    match v[2].as_str() {
        None => Ok(AppTarget::Named(name)),
        Some(path) => Ok(AppTarget::Path(name, path.into())),
    }
}
fn operation(args: &[String]) -> Result<Outcome> {
    let v = diag_cli(30, args);
    let kind = v[0].as_str().unwrap();
    let flags = v.get(1).and_then(Value::as_u64).unwrap_or_default();
    let options = Options {
        simulator: flags & 1 != 0,
        development: flags & 2 != 0,
        reference: flags & 4 != 0,
    };
    let name = || v[2].as_str().unwrap();
    let path = || Path::new(v[3].as_str().unwrap());
    let finish = |manifest: &str, commit: &str| {
        let mut fields = diag_cli(34, &[kind.into(), manifest.into(), commit.into()]);
        let text = fields.pop().unwrap().as_str().unwrap().to_owned();
        let mut object = serde_json::Map::new();
        for pair in fields.chunks_exact(2) {
            object.insert(pair[0].as_str().unwrap().into(), pair[1].clone());
        }
        Ok(Outcome::new(Value::Object(object), text))
    };
    let product = match kind {
        "stage" => return Command::Stage.run(args),
        "launch" => return Command::Launch.run(args),
        "qualify" => return exact_apple_tool::qualify(),
        "prebuild_host" => {
            build::prebuild_host()?;
            return finish("", "");
        }
        "test_host" => {
            let mut job = DiagEffects::open(7, 0);
            assert_eq!(job.op(), 28);
            let inputs = build::prebuild_host();
            job.complete(0, u64::from(inputs.is_err()), 0);
            let inputs = inputs?;
            assert_eq!(job.op(), 21);
            let status = std::process::Command::new(&inputs.check)
                .arg(&inputs.session)
                .arg(&inputs.development)
                .status();
            job.complete(
                u64::from(!matches!(&status,Ok(s) if s.success())),
                status
                    .as_ref()
                    .err()
                    .map_or(0, |e| e.raw_os_error().unwrap_or(-1) as u64),
                0,
            );
            if job.error() != 0 {
                let message = match status {
                    Ok(s) => diag_cli(66, &[s.to_string()]),
                    Err(e) => diag_cli(67, &[inputs.check.display().to_string(), e.to_string()]),
                };
                return Err(message[0].as_str().unwrap().into());
            }
            return finish("", "");
        }
        "pack-dev-sim" | "pack-dev-device" => {
            let mut job = DiagEffects::open(if v[2].is_null() { 9 } else { 8 }, 0);
            let commit = if job.op() == 21 {
                let git = diag_cli(62, &[String::new()]);
                let args: Vec<String> = git[1..]
                    .iter()
                    .map(|s| s.as_str().unwrap().to_owned())
                    .collect();
                let result = exact_apple_tool::run(git[0].as_str().unwrap(), &args);
                job.complete(0, u64::from(result.is_err()), 0);
                result?
            } else {
                v[2].as_str().unwrap().to_owned()
            };
            assert_eq!(job.op(), 28);
            let out = Path::new(v[1].as_str().unwrap());
            let manifest = if kind == "pack-dev-sim" {
                build::dev_host::pack_dev_sim(out, &commit)
            } else {
                build::dev_host::pack_dev_device(out, &commit)
            };
            job.complete(0, u64::from(manifest.is_err()), 0);
            return finish(&manifest?.display().to_string(), &commit);
        }
        "prebuild" => {
            build::prebuild(options.simulator)?;
            return finish("", "");
        }
        "prebuild_ibex_carrier" => {
            build::prebuild_ibex_carrier(options.simulator)?;
            return finish("", "");
        }
        "build" => build::build(options)?,
        "build_core" => build::build_core(options)?,
        "build_core_seed" => build::build_core_seed(options)?,
        "build_tier2" => build::build_tier2(options)?,
        "build_app_core" => build::build_app_core(options, name())?,
        "build_app_core_from" => build::build_app_core_from(options, name(), path())?,
        "build_app_core_seed" => build::build_app_core_seed(options, name())?,
        "build_app" => build::build_app(options, name())?,
        "build_app_from" => build::build_app_from(options, name(), path())?,
        _ => return Err(diag_usage(&Value::Array(v))),
    };
    build::outcome(&product)
}

fn main() {
    let started = DiagEffects::once(12, 25, Instant::now);
    let original: Vec<String> = DiagEffects::once(5, 24, || std::env::args().collect());
    // Rust's skip(1): a process started with an empty argv has no arguments.
    let result = operation(original.get(1..).unwrap_or_default());
    let command = diag_cli(32, &original);
    let verb = command[0].as_str().unwrap();
    let argv = command[1..]
        .iter()
        .map(|a| a.as_str().unwrap().to_owned())
        .collect();
    let (wire, _) = diag_envelope(verb, argv, started, result);
    let fields = diag_leaves(&wire, true);
    let mut job = DiagEffects::open(6, (fields.len() - 1) as u64);
    while job.op() == 29 {
        match job.handle() {
            1 => println!("{}", std::str::from_utf8(&wire).unwrap()),
            2 => eprintln!("{}", fields[job.index()].as_str().unwrap()),
            _ => unreachable!(),
        }
        job.complete(0, 0, 0);
    }
    assert_eq!(job.op(), 30);
    std::process::exit(fields[0].as_i64().unwrap() as i32)
}
