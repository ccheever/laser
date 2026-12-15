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
fn failure(stage: u32, path: &str, e: impl ToString) -> (u8, String) {
    let s = e.to_string();
    let mut buf = vec![0; path.len() + s.len() + 128];
    let r = ffi::mcp_exit(stage, path.as_bytes(), s.as_bytes(), &mut buf).unwrap();
    buf.truncate(r as u32 as usize);
    ((r >> 32) as u8, String::from_utf8(buf).unwrap())
}
fn run() -> Result<(), (u8, String)> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if select(&args, "", 0).map_err(|s| failure(0, "", s))? == 10 {
        let mut session =
            DevPreflightSession::new(&args[1]).map_err(|e| failure(1, &args[1], e))?;
        return session
            .serve_stdio(io::stdin().lock(), io::stdout().lock())
            .map_err(|e| failure(4, "", e));
    }
    let mut path = PathBuf::from(&args[1]);
    let mut component = [0u8; 32];
    let n = ffi::mcp_cli_suffix(path.is_dir(), &mut component).unwrap() as usize;
    if n > 0 {
        path.push(std::str::from_utf8(&component[..n]).unwrap())
    }
    let file = path.to_string_lossy();
    select(&args, &file, if path.is_file() { 2 } else { 1 }).map_err(|s| failure(0, "", s))?;
    let plan = contract::compile_path(&path).map_err(|e| failure(2, &file, e))?;
    let m = agent_manifest(&plan).map_err(|e| failure(3, "", e))?;
    let result = match select(&args, &file, 3).map_err(|s| failure(0, "", s))? {
        20 => m.to_json(),
        21 => public_web_manifest(&m).to_json(),
        22 => project_mcp_progressive(&m),
        23 => project_webmcp(&m).into(),
        24 => project_apple_intents(&m).into(),
        25 => project_android_appfunctions(&m).into(),
        _ => unreachable!(),
    };
    let bytes = result.to_string();
    let mut tape = vec![0; bytes.len()];
    let mut buf = vec![0; bytes.len() * 2 + 256];
    loop {
        let n = ffi::base_json_pretty(bytes.as_bytes(), &mut tape, &mut buf).unwrap();
        if n == -1 {
            buf.resize(buf.len() * 2, 0);
            continue;
        }
        if n < 0 {
            return Err(failure(6, "", "invalid JSON"));
        }
        buf.truncate(n as usize);
        break;
    }
    writeln!(
        io::stdout().lock(),
        "{}",
        std::str::from_utf8(&buf).unwrap()
    )
    .map_err(|e| failure(5, "", e))
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, msg)) => {
            eprintln!("{msg}");
            ExitCode::from(code)
        }
    }
}
