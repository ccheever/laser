//! @ref LLP 0034.004#native-k-modules — select the source language once,
//! and retain K coordinates and graph obligations through publication.
use crate::jstr;
use laser_ir::{
    Diagnostic, ProgramIr, load_k_program, load_program_dir_with_std,
    load_program_from_disk_with_std,
};
use std::{fs, path::Path};

/// None keeps individual replay. The optional number bounds simultaneous
/// checker processes, independent of the number of modules in each batch.
#[derive(Clone, Copy)]
pub(crate) struct Batch<'a> {
    pub flag: &'a str,
    pub workers: usize,
}

impl<'a> Batch<'a> {
    pub fn parse(flag: &'a str) -> Result<Self, String> {
        if flag == "--batch-lean" {
            return Ok(Self { flag, workers: 8 });
        }
        let max = laser_sunfish::SunfishCache::MAX_REPLAY_WORKERS;
        let workers = flag.strip_prefix("--batch-lean=")
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse().ok())
            .filter(|n| (1..=max).contains(n))
            .ok_or_else(|| format!("expected --batch-lean or --batch-lean=N with 1 <= N <= {max}"))?;
        Ok(Self { flag, workers })
    }
}

pub(crate) fn load(
    path: &Path,
    std: Option<&Path>,
    k_dir: bool,
) -> Result<(ProgramIr, String), String> {
    let dir = path.is_dir();
    let program = if k_dir {
        load_k_program(path)?
    } else if dir {
        load_program_dir_with_std(path, std)?
    } else {
        load_program_from_disk_with_std(path, std)?
    };
    let k = !program.k_sources.is_empty();
    let language = if k { "k" } else { "beam" };
    let mut roots = Vec::new();
    let mut omitted = Vec::new();
    if dir {
        for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
            let p = entry.map_err(|e| e.to_string())?.path();
            let Some(ext @ ("lsrk" | "lsr")) = p.extension().and_then(|e| e.to_str()) else {
                continue;
            };
            let name = p
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("expected UTF-8 source filename")?;
            if (ext == "lsrk") == k {
                roots.push(jstr(name));
            } else {
                omitted.push(jstr(name));
            }
        }
        roots.sort();
        omitted.sort();
        let suffix = if k { "lsrk" } else { "lsr" };
        let mut selected = program
            .modules
            .iter()
            .filter(|m| !m.name.starts_with("std."))
            .map(|m| jstr(&format!("{}.{suffix}", m.name)))
            .collect::<Vec<_>>();
        selected.sort();
        if roots != selected {
            return Err("source directory changed or contains unreadable modules".into());
        }
        if !omitted.is_empty() {
            eprintln!(
                "selected {language} roots, omitted {}. Use --k-modules for all K roots or name an entry file.",
                omitted.join(", ")
            );
        }
    } else {
        roots.push(jstr(
            path.file_name()
                .unwrap()
                .to_str()
                .ok_or("expected UTF-8 entry")?,
        ));
    }
    Ok((
        program,
        format!(
            r#","language":"{language}","roots":[{}],"omitted":[{}]"#,
            roots.join(","),
            omitted.join(",")
        ),
    ))
}

pub(crate) fn source_name(name: &str) -> String {
    if name == laser_syntax::compact::BUNDLED_FMT {
        "std/fmt_bytes.lsr".into()
    } else {
        format!("{name}.lsrk")
    }
}

pub(crate) fn diagnostic(p: &ProgramIr, name: &str, d: &Diagnostic) -> String {
    let prefix = p
        .k_sources
        .get(name)
        .and_then(|map| map.origin(d.span))
        .map_or_else(
            || name.to_owned(),
            |o| {
                if o.expansion == "verbatim" {
                    format!("{}: line {}", source_name(name), o.line)
                } else {
                    format!("{name}.lsrk: K line {}", o.line)
                }
            },
        );
    format!("{prefix}: [{}] {}", d.code, d.message)
}
