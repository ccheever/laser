use exact_apple_tool::{
    build::{self, Options},
    diag_call, diag_usage, envelope_of,
    launch::Command,
    Failure, Result,
};
use exact_op::Outcome;
use serde_json::{to_vec, Value};
use std::{path::Path, time::Instant};

enum AppTarget {
    Named(String),
    Path(String, std::path::PathBuf),
}
fn parse_app_target(raw: &str) -> Result<AppTarget> {
    let v: Value = diag_call(31, to_vec(&[raw]).unwrap());
    let name = v[0].as_str().unwrap();
    if v[1].is_null() {
        return Ok(AppTarget::Named(name.into()));
    }
    if name == "cli.unexpected-argument" {
        return Err(diag_usage(&v));
    }
    Ok(AppTarget::Path(name.into(), v[1].as_str().unwrap().into()))
}
fn operation(args: &[String]) -> Result<Outcome> {
    let v: Value = diag_call(30, to_vec(args).unwrap());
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
        let (result, text): (Value, String) =
            diag_call(34, to_vec(&(kind, manifest, commit)).unwrap());
        Ok(Outcome::new(result, text))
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
            let inputs = build::prebuild_host()?;
            let status = std::process::Command::new(&inputs.check)
                .arg(&inputs.session)
                .arg(&inputs.development)
                .status()
                .map_err(|e| format!("run {}: {e}; rerun prebuild host", inputs.check.display()))?;
            if !status.success() {
                return Err(
                    format!("input-check refused the optimized host inputs ({status})").into(),
                );
            }
            return finish("", "");
        }
        "pack-dev-sim" | "pack-dev-device" => {
            let commit = match v[2].as_str() {
                Some(s) => s.to_owned(),
                None => exact_apple_tool::run(
                    "git",
                    &exact_apple_tool::strings(&["rev-parse", "HEAD"]),
                )?,
            };
            let out = Path::new(v[1].as_str().unwrap());
            let manifest = if kind == "pack-dev-sim" {
                build::dev_host::pack_dev_sim(out, &commit)?
            } else {
                build::dev_host::pack_dev_device(out, &commit)?
            };
            return finish(&manifest.display().to_string(), &commit);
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
        _ => return Err(diag_usage(&v)),
    };
    build::outcome(&product)
}

fn main() {
    let started = Instant::now();
    let original: Vec<String> = std::env::args().collect();
    let args = &original[1..];
    let result = operation(args);
    let (verb, argv): (String, Vec<String>) = diag_call(32, to_vec(&(args, &original)).unwrap());
    let e = envelope_of(&verb, argv, started, result);
    println!("{}", serde_json::to_string(&e).unwrap());
    let lines: Vec<String> = diag_call(33, to_vec(&(e.result,)).unwrap());
    for line in lines {
        eprintln!("{line}")
    }
    std::process::exit(e.exit_code)
}
