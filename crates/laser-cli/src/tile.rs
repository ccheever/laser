//! @ref LLP 0010#576-build-plan — explicit IR files precede Laser tile syntax.
use crate::output::{Output, record};
use laser_core::Json;
use laser_tile::lowered::MatmulLowering;
use laser_tile::*;
use std::collections::BTreeMap;

#[path = "tile_attention.rs"]
mod named_attention;
#[path = "tile_tune.rs"]
mod tuning;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TileCommand {
    mode: String,
    path: String,
    parameters: Parameters,
    threads: usize,
    matmul: MatmulLowering,
    device: bool,
    debug_skip_checks: bool,
    inputs: BTreeMap<String, String>,
    outputs: BTreeMap<String, String>,
    tuning: Option<tuning::Command>,
}

pub(crate) fn parse(args: &[&str]) -> std::result::Result<TileCommand, String> {
    if args.first() == Some(&"tune") || args.get(1) == Some(&"--schedule") {
        return Ok(TileCommand {
            mode: "tune".into(),
            path: String::new(),
            parameters: Parameters::new(),
            threads: 32,
            matmul: MatmulLowering::Simdgroup,
            device: false,
            debug_skip_checks: false,
            inputs: BTreeMap::new(),
            outputs: BTreeMap::new(),
            tuning: Some(tuning::parse(args)?),
        });
    }
    let usage = || {
        "use laser tile check|emit|run <file.tile> --param NAME=VALUE ... [--threads N] [--matmul mpp|simdgroup|scalar] [--scalar] [--device] [--input NAME=FILE] [--output NAME=FILE] [--debug-skip-checks (DEBUG ONLY: unchecked code)]".to_owned()
    };
    let [mode, path, rest @ ..] = args else {
        return Err(usage());
    };
    if !matches!(*mode, "check" | "emit" | "run") || path.starts_with('-') {
        return Err(usage());
    }
    let mut command = TileCommand {
        mode: mode.to_string(),
        path: path.to_string(),
        parameters: Parameters::new(),
        threads: 32,
        matmul: MatmulLowering::Simdgroup,
        device: false,
        debug_skip_checks: false,
        inputs: BTreeMap::new(),
        outputs: BTreeMap::new(),
        tuning: None,
    };
    let (mut i, mut seen_threads, mut seen_matmul) = (0, false, false);
    while i < rest.len() {
        match rest[i] {
            "--param" => {
                let (name, value) = rest
                    .get(i + 1)
                    .and_then(|v| v.split_once('='))
                    .ok_or_else(usage)?;
                let value = value
                    .parse::<i64>()
                    .map_err(|_| format!("invalid integer parameter '{name}={value}'"))?;
                if command.parameters.insert(name.into(), value).is_some() {
                    return Err(format!("duplicate parameter '{name}'"));
                }
                i += 2;
            }
            "--threads" if !seen_threads && *mode != "check" => {
                command.threads = rest
                    .get(i + 1)
                    .ok_or_else(usage)?
                    .parse()
                    .map_err(|_| usage())?;
                seen_threads = true;
                i += 2;
            }
            "--scalar" if !seen_matmul && *mode != "check" => {
                command.matmul = MatmulLowering::Scalar;
                seen_matmul = true;
                i += 1;
            }
            "--matmul" if !seen_matmul && *mode != "check" => {
                command.matmul = match *rest.get(i + 1).ok_or_else(usage)? {
                    "mpp" => MatmulLowering::Mpp,
                    "simdgroup" => MatmulLowering::Simdgroup,
                    "scalar" => MatmulLowering::Scalar,
                    _ => return Err(usage()),
                };
                seen_matmul = true;
                i += 2;
            }
            "--device" if !command.device && *mode == "run" => {
                command.device = true;
                i += 1;
            }
            "--debug-skip-checks" if !command.debug_skip_checks && *mode != "check" => {
                command.debug_skip_checks = true;
                i += 1;
            }
            flag @ ("--input" | "--output") if *mode == "run" => {
                let (name, file) = rest
                    .get(i + 1)
                    .and_then(|v| v.split_once('='))
                    .filter(|(n, f)| !n.is_empty() && !f.is_empty())
                    .ok_or_else(usage)?;
                let bindings = if flag == "--input" {
                    &mut command.inputs
                } else {
                    &mut command.outputs
                };
                if bindings.insert(name.into(), file.into()).is_some() {
                    return Err(format!("duplicate {flag} binding '{name}'"));
                }
                i += 2;
            }
            _ => return Err(usage()),
        }
    }
    Ok(command)
}

pub(crate) fn execute(
    command: TileCommand,
    out: &mut Output<'_>,
) -> std::result::Result<i32, String> {
    if let Some(tuning) = command.tuning {
        return tuning::execute(tuning, out);
    }
    let source =
        std::fs::read_to_string(&command.path).map_err(|e| format!("{}: {e}", command.path))?;
    let kernel = laser_tile::parse(&source).map_err(|e| e.to_string())?;
    let instance = instantiate(&kernel, &command.parameters).map_err(|e| {
        if e.code == "E_PARAMETER" {
            format!(
                "{e}; parameterized tile validation requires --param NAME=VALUE for each of [{}]",
                kernel.parameters.join(", ")
            )
        } else {
            e.to_string()
        }
    })?;
    if command.mode != "check" && attention::operation(&instance).is_ok() {
        return named_attention::execute(command, instance, &source, out);
    }
    if command.mode == "emit" {
        let program = lower(
            &instance,
            LoweringOptions {
                threads_per_threadgroup: command.threads,
                matmul: command.matmul,
            },
        )
        .map_err(|e| e.to_string())?;
        let source = if command.debug_skip_checks {
            print_msl_debug_unchecked(&program)
        } else {
            emit(&program).map_err(|e| e.to_string())?
        };
        out.text(&source);
        return Ok(0);
    }
    let revision = laser_core::revision_of(&[command.path.as_bytes(), source.as_bytes()]);
    let mut record = record("tile", &revision);
    record.set("command", command.mode.as_str());
    record.set("kernel", kernel.name.as_str());
    if command.mode == "run" {
        record.set(
            "pattern_check",
            if command.debug_skip_checks {
                "DEBUG ONLY: UNCHECKED"
            } else {
                "checked"
            },
        );
    }
    let mut params = Json::object();
    for (name, value) in &command.parameters {
        params.set(name, *value);
    }
    record.set("parameters", params);
    if command.mode == "check" {
        record.set("status", "valid");
        record.set(
            "text",
            format!("{}: valid; grid {:?}", kernel.name, instance.grid()),
        );
        out.emit(record);
        return Ok(0);
    }
    let program = lower(
        &instance,
        LoweringOptions {
            threads_per_threadgroup: command.threads,
            matmul: command.matmul,
        },
    )
    .map_err(|e| e.to_string())?;
    if !command.debug_skip_checks {
        check(&program).map_err(|e| e.to_string())?;
    }
    let mut input = synthetic_buffers(&instance);
    for (name, path) in &command.inputs {
        let buffer = kernel
            .buffers
            .iter()
            .find(|b| b.name == *name && b.access == Access::Read)
            .ok_or_else(|| format!("--input '{name}' must name a read buffer"))?;
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        input.insert(
            name.clone(),
            buffer_from_bytes(buffer.element, &bytes).map_err(|e| e.to_string())?,
        );
    }
    for name in command.outputs.keys() {
        if !kernel
            .buffers
            .iter()
            .any(|b| b.name == *name && b.access == Access::Write)
        {
            return Err(format!("--output '{name}' must name a write buffer"));
        }
    }
    let mut reference = input.clone();
    interpret(&instance, &mut reference).map_err(|e| e.to_string())?;
    let mut result = reference.clone();
    let mut text = format!("{}: reference complete", kernel.name);
    record.set("status", "reference");
    record.set(
        "inputs",
        if command.inputs.is_empty() {
            "deterministic synthetic"
        } else {
            "files plus synthetic for unbound inputs"
        },
    );
    if command.device {
        let envelopes =
            comparison_envelopes(&instance, &program, &input).map_err(|e| e.to_string())?;
        let mut actual = input;
        let run = if command.debug_skip_checks {
            run_device_debug_unchecked(&program, &mut actual)
        } else {
            run_device(&program, &mut actual)
        }
        .map_err(|e| e.to_string())?;
        let comparison = compare_outputs(&instance, &reference, &actual, &envelopes)
            .map_err(|e| e.to_string())?;
        let mut declared = Json::object();
        for (name, envelope) in envelopes {
            let mut e = Json::object();
            match envelope {
                Envelope::BitExact => e.set("kind", "bit-exact"),
                Envelope::Tolerance { absolute, relative } => {
                    e.set("kind", "tolerance");
                    e.set("absolute", absolute);
                    e.set("relative", relative);
                }
            }
            declared.set(name, e);
        }
        record.set("envelopes", declared);
        record.set("status", "agreement");
        record.set("device", run.device.as_str());
        record.set("gpu_start_seconds", run.gpu_start_seconds);
        record.set("gpu_end_seconds", run.gpu_end_seconds);
        record.set("device_seconds", run.device_seconds);
        record.set("maximum_absolute_error", comparison.maximum_absolute_error);
        record.set("matrix_operations", program.matrix_operations());
        text = format!(
            "{}: agreement ({} elements, max absolute error {}); device {:.3} us on {}",
            kernel.name,
            comparison.elements,
            comparison.maximum_absolute_error,
            run.device_seconds * 1e6,
            run.device
        );
        result = actual;
    }
    let mut outputs = Json::object();
    for b in kernel.buffers.iter().filter(|b| b.access == Access::Write) {
        let bytes = buffer_bytes(&result[&b.name]);
        let hash = bytes.iter().fold(0xcbf29ce484222325u64, |a, b| {
            (a ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        });
        let mut output = Json::object();
        output.set("elements", result[&b.name].len());
        output.set("fnv1a64", format!("{hash:016x}"));
        if let Some(path) = command.outputs.get(&b.name) {
            std::fs::write(path, bytes).map_err(|e| format!("{path}: {e}"))?;
            output.set("file", path.as_str());
        }
        outputs.set(b.name.clone(), output);
    }
    record.set("outputs", outputs);
    if command.debug_skip_checks {
        text = format!("DEBUG ONLY: UNCHECKED; {text}");
    }
    record.set("text", text);
    out.emit(record);
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn cli_checks_emits_and_runs_real_tile_file() {
        let path = format!(
            "{}/../laser-tile/examples/vector_add.tile",
            env!("CARGO_MANIFEST_DIR")
        );
        for mode in ["check", "emit", "run"] {
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            let code = crate::run_with_io(
                &args(&["tile", mode, &path, "--param", "N=19", "--param", "BN=8"]),
                &mut std::io::empty(),
                &mut stdout,
                &mut stderr,
            );
            let output = String::from_utf8(stdout).unwrap();
            assert_eq!(code, 0, "{output}\n{}", String::from_utf8_lossy(&stderr));
            assert!(output.contains(match mode {
                "check" => "valid",
                "emit" => "kernel void tile_vector_add",
                _ => "reference complete",
            }));
        }
    }
    #[test]
    fn rejects_bad_tile_flags_and_parameters() {
        for values in [
            &["run", "x", "--param", "N=1", "--param", "N=2"][..],
            &["emit", "x", "--device"],
            &["check", "x", "--scalar"],
            &["run", "x", "--threads", "x"],
            &["emit", "x", "--param", "N=x"],
            &["run", "x", "--input", "A="],
            &["emit", "x", "--matmul", "unknown"],
            &["emit", "x", "--scalar", "--matmul", "mpp"],
            &["check", "x", "--debug-skip-checks"],
            &["emit", "x", "--debug-skip-checks", "--debug-skip-checks"],
        ] {
            assert!(parse(values).is_err());
        }
        let path = format!(
            "{}/../laser-tile/examples/vector_add.tile",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        assert_eq!(
            crate::run_with_io(
                &args(&["tile", "check", &path]),
                &mut std::io::empty(),
                &mut stdout,
                &mut stderr
            ),
            2
        );
        assert!(String::from_utf8(stdout).unwrap().contains("E_PARAMETER"));
    }

    #[test]
    fn debug_escape_is_explicitly_labeled_in_emit_and_reference_run() {
        let path = format!(
            "{}/../laser-tile/examples/vector_add.tile",
            env!("CARGO_MANIFEST_DIR")
        );
        for mode in ["emit", "run"] {
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            let code = crate::run_with_io(
                &args(&[
                    "tile",
                    mode,
                    &path,
                    "--param",
                    "N=3",
                    "--param",
                    "BN=8",
                    "--debug-skip-checks",
                    "--human",
                ]),
                &mut std::io::empty(),
                &mut stdout,
                &mut stderr,
            );
            assert_eq!(code, 0, "{}", String::from_utf8_lossy(&stderr));
            assert!(
                String::from_utf8(stdout)
                    .unwrap()
                    .contains("DEBUG ONLY: UNCHECKED")
            );
        }
    }
}
