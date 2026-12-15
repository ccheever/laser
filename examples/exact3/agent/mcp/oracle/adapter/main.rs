use contract::agent_manifest::*;
use exact_agent_mcp::{ffi, DevPreflightSession};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

fn select(args: &[String], file: &str, stage: u32) -> Result<u32, String> {
    let input = format!(" {}", serde_json::json!([args, file]));
    let mut buf = vec![0; input.len() + 256];
    let r = ffi::mcp_cli(input.as_bytes(), stage, &mut buf).unwrap();
    let tag = (r >> 32) as u32;
    if tag == 2 {
        return Err(serde_json::from_str(&format!(
            "\"{}\"",
            std::str::from_utf8(&buf[..r as u32 as usize]).unwrap()
        ))
        .unwrap());
    }
    Ok(tag)
}
fn run() -> Result<(), (u8, String)> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if select(&args, "", 0).map_err(|s| (2, s))? == 10 {
        let mut session = DevPreflightSession::new(&args[1])
            .map_err(|e| (2, format!("cannot open workspace `{}`: {e}", args[1])))?;
        return session
            .serve_stdio(io::stdin().lock(), io::stdout().lock())
            .map_err(|e| (1, format!("stdio error: {e}")));
    }
    let mut path = PathBuf::from(&args[1]);
    if path.is_dir() {
        path.push("app.contract")
    }
    let file = path.to_string_lossy();
    select(&args, &file, if path.is_file() { 2 } else { 1 }).map_err(|s| (2, s))?;
    let plan = contract::compile_path(&path)
        .map_err(|e| (2, format!("failed to compile `{file}`: {e}")))?;
    let m =
        agent_manifest(&plan).map_err(|e| (2, format!("failed to derive agent manifest: {e}")))?;
    let result = match select(&args, &file, 3).map_err(|s| (2, s))? {
        20 => m.to_json(),
        21 => public_web_manifest(&m).to_json(),
        22 => project_mcp_progressive(&m),
        23 => project_webmcp(&m).into(),
        24 => project_apple_intents(&m).into(),
        25 => project_android_appfunctions(&m).into(),
        _ => unreachable!(),
    };
    let bytes = result.to_string();
    let mut buf = vec![0; ffi::mcp_pretty(bytes.as_bytes(), &mut []).unwrap() as usize];
    ffi::mcp_pretty(bytes.as_bytes(), &mut buf).unwrap();
    writeln!(
        io::stdout().lock(),
        "{}",
        std::str::from_utf8(&buf).unwrap()
    )
    .map_err(|e| (1, format!("failed to write output: {e}")))
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, msg)) => {
            eprintln!("exact-agent-mcp: {msg}");
            ExitCode::from(code)
        }
    }
}
