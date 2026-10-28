//! @ref LLP 0001.003#1-the-laser-command — JSON lines and source revisions
mod args;
mod audit;
mod audit_check;
mod commands;
pub mod conformance;
mod context;
mod divergences;
mod format;
mod format_read;
mod fragment;
// Compile the showcase's sole projection directly without adding a dependency.
use fragment::{LexOut, Refusal, Token};
#[path = "../../../showcase/lexer/common/src/project.rs"]
mod fragment_projection;
mod input;
mod interface;
mod lean;
mod lean_emit;
mod native;
mod nodes;
mod obligations;
mod output;
mod prove;
mod query;
mod query_support;
pub mod session;
mod session_compile;
mod session_fakes;
mod session_names;
mod session_types;
mod stub_bodies;
mod test_support;
mod tile;
#[path = "../why/mod.rs"]
pub mod why;
use std::io::{BufRead, IsTerminal, Write};

pub fn run(args: &[String], stdin: &mut dyn BufRead, stdout: &mut dyn Write) -> i32 {
    run_os(
        &args.iter().map(Into::into).collect::<Vec<_>>(),
        stdin,
        stdout,
    )
}

pub fn run_os(args: &[std::ffi::OsString], stdin: &mut dyn BufRead, stdout: &mut dyn Write) -> i32 {
    run_with_os_terminal_io(
        args,
        stdin,
        stdout,
        &mut std::io::stderr(),
        std::io::stdout().is_terminal(),
    )
}

/// Explicit streams let embedders preserve the same stdout contract as the executable.
pub fn run_with_io(
    args: &[String],
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> i32 {
    run_with_terminal_io(args, stdin, stdout, stderr, false)
}

fn run_with_terminal_io(
    args: &[String],
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    terminal: bool,
) -> i32 {
    run_with_os_terminal_io(
        &args.iter().map(Into::into).collect::<Vec<_>>(),
        stdin,
        stdout,
        stderr,
        terminal,
    )
}

fn run_with_os_terminal_io(
    os_args: &[std::ffi::OsString],
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    terminal: bool,
) -> i32 {
    // Lossy text here selects output formatting only; parse_os preserves all
    // application bytes and rejects invalid UTF-8 in CLI flags and paths.
    let args = os_args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    let flags = &args[..args.iter().position(|a| a == "--").unwrap_or(args.len())];
    let human =
        !flags.iter().any(|a| a == "--json") && (terminal || flags.iter().any(|a| a == "--human"));
    let is_run = args
        .iter()
        .find(|a| !matches!(a.as_str(), "--human" | "--json"))
        .is_some_and(|a| a == "run");
    let parsed = args::parse_os(os_args);
    let is_run = is_run && !matches!(&parsed, Ok(args::Command::Help(_)));
    let base = parsed.as_ref().map(|command| command.base());
    let mut records = match &base {
        Ok(args::Command::Run(source, _, Some(path), _)) if path != "/dev/stderr" => {
            match open_records(source, path) {
                Ok(file) => Some(file),
                Err(message) => {
                    let mut out = output::Output::new(stderr, !flags.iter().any(|a| a == "--json"));
                    emit_error(&mut out, &message);
                    return 2;
                }
            }
        }
        _ => None,
    };
    // @ref LLP 0001.003#1-the-laser-command — application bytes and records have separate streams
    let mut out = if is_run {
        output::Output::for_run(
            stdout,
            stderr,
            records.as_mut().map(|f| f as &mut dyn Write),
            human,
            matches!(&base, Ok(args::Command::Run(_, _, Some(path), _)) if path == "/dev/stderr"),
            flags.iter().any(|a| a == "--json"),
        )
    } else {
        output::Output::with_summary(stdout, stderr, human)
    };
    let result = parsed.and_then(|command| commands::execute(command, stdin, &mut out));
    let code = match result {
        Ok(code) => code,
        Err(message) => {
            if is_run {
                let mut record = output::record("error", &laser_core::revision_of(&[]));
                record.set("message", &*message);
                out.run_error(record);
                out.flush();
                return 2;
            }
            emit_error(&mut out, &message);
            2
        }
    };
    out.flush();
    if out.failed() { 2 } else { code }
}

fn open_records(source: &str, path: &str) -> Result<std::fs::File, String> {
    let overlap = || "records path would overwrite a program source file".to_owned();
    if records_overlap_source(source, path) {
        return Err(overlap());
    }
    let inputs = input::Inputs::read(&[source.to_owned()])?;
    // Validate the opened destination before truncating: canonical paths do not identify hard links.
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)
        .map_err(|e| format!("{path}: {e}"))?;
    let destination = file.metadata().map_err(|e| format!("{path}: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        for source in &inputs.paths {
            let metadata =
                std::fs::metadata(source).map_err(|e| format!("{}: {e}", source.display()))?;
            if (metadata.dev(), metadata.ino()) == (destination.dev(), destination.ino()) {
                return Err(overlap());
            }
        }
    }
    if destination.is_file() {
        file.set_len(0).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(file)
}

fn records_overlap_source(source: &str, records: &str) -> bool {
    use std::path::Path;
    let Ok(source) = Path::new(source).canonicalize() else {
        return false;
    };
    let records = Path::new(records);
    let resolved = records.canonicalize().ok().or_else(|| {
        let parent = records
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Some(parent.canonicalize().ok()?.join(records.file_name()?))
    });
    resolved.is_some_and(|records| {
        records == source
            || source.is_dir()
                && records.starts_with(&source)
                && records.extension().is_some_and(|ext| ext == "lsr")
    })
}

fn emit_error(out: &mut output::Output<'_>, message: &str) {
    let mut record = output::record("error", &laser_core::revision_of(&[]));
    record.set("message", message);
    out.emit(record);
}

#[cfg(test)]
mod review_tests;

#[cfg(test)]
mod specification_tests;

#[cfg(test)]
mod argument_tests;
