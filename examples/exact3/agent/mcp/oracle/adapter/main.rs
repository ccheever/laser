// One synchronous host effect per request. K selects the next action,
// including the projection, failure message and process exit code.
use contract::agent_manifest::*;
use exact_agent_mcp::{ffi, DevPreflightSession};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut path = PathBuf::from(args.get(1).cloned().unwrap_or_default());
    let (mut session, mut plan, mut manifest) = (None, None, None);
    let mut projected = String::new();
    let mut output = Vec::new();
    let mut action = 0;
    let mut yes = false;
    let mut failure: Option<String> = None;
    loop {
        let file = path.to_string_lossy();
        let input = format!(" {}", serde_json::json!([args, file]));
        let error = failure.as_deref().unwrap_or("");
        let mut buf = vec![0; input.len() + error.len() + 256];
        let result = ffi::mcp_process(
            input.as_bytes(),
            action,
            yes,
            failure.is_some(),
            file.as_bytes(),
            error.as_bytes(),
            &mut buf,
        )
        .unwrap();
        action = (result >> 32) as u32;
        buf.truncate(result as u32 as usize);
        let msg = std::str::from_utf8(&buf).unwrap();
        yes = false;
        match action {
            0 => return ExitCode::SUCCESS,
            1 | 2 if failure.is_some() => {
                eprintln!("{msg}");
                return ExitCode::from(action as u8);
            }
            2 => {
                failure = Some(serde_json::from_str(&format!("\"{msg}\"")).unwrap());
            }
            10 => match DevPreflightSession::new(&path) {
                Ok(s) => session = Some(s),
                Err(e) => failure = Some(e.to_string()),
            },
            11 => yes = path.is_dir(),
            12 => match contract::compile_path(&path) {
                Ok(p) => plan = Some(p),
                Err(e) => failure = Some(e.to_string()),
            },
            13 => path.push(msg),
            14 => yes = path.is_file(),
            15 => match agent_manifest(plan.as_ref().unwrap()) {
                Ok(m) => manifest = Some(m),
                Err(e) => failure = Some(e.to_string()),
            },
            16 => {
                failure = session
                    .as_mut()
                    .unwrap()
                    .serve_stdio(io::stdin().lock(), io::stdout().lock())
                    .err()
                    .map(|e| e.to_string())
            }
            17 => {
                let mut tape = vec![0; projected.len()];
                output.resize(projected.len() * 2 + 256, 0);
                loop {
                    let n = ffi::base_json_pretty(projected.as_bytes(), &mut tape, &mut output)
                        .unwrap();
                    if n == -1 {
                        output.resize(output.len() * 2, 0);
                        continue;
                    }
                    if n < 0 {
                        failure = Some("invalid JSON".to_owned());
                    } else {
                        output.truncate(n as usize);
                    }
                    break;
                }
            }
            18 => {
                failure = writeln!(
                    io::stdout().lock(),
                    "{}",
                    std::str::from_utf8(&output).unwrap()
                )
                .err()
                .map(|e| e.to_string())
            }
            20..=25 => {
                let m = manifest.as_ref().unwrap();
                projected = match action {
                    20 => m.to_json(),
                    21 => public_web_manifest(m).to_json(),
                    22 => project_mcp_progressive(m),
                    23 => project_webmcp(m).into(),
                    24 => project_apple_intents(m).into(),
                    25 => project_android_appfunctions(m).into(),
                    _ => unreachable!(),
                }
                .to_string();
            }
            _ => unreachable!(),
        }
    }
}
