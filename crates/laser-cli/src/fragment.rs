//! @ref LLP 0002.003#34-producers — opt-in fragment extraction and interpretation
#[path = "fragment_verify.rs"]
mod runner;
#[cfg(test)]
#[path = "fragment_tests.rs"]
mod tests;
use crate::{
    commands::Compilation,
    output::{Output, record},
};
use laser_core::Json;
use laser_native::fragment::{self, Snapshot};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LexOut {
    pub ntok: usize,
    pub nref: usize,
    pub consumed: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Token {
    pub start: u32,
    pub end: u32,
    pub line: u32,
    pub col_kind: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub id: u32,
    pub line: u32,
    pub col: u32,
}

fn validator() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../validator")
}
fn fingerprint(names: &[&str]) -> String {
    let mut missing = vec![];
    let parts = names
        .iter()
        .map(|name| {
            let p = validator().join("Validator/Showcase").join(name);
            fs::read(p).unwrap_or_else(|_| {
                missing.push(*name);
                format!("unavailable:{name}").into_bytes()
            })
        })
        .collect::<Vec<_>>();
    let hash = laser_core::revision_of(&parts.iter().map(Vec::as_slice).collect::<Vec<_>>());
    if missing.is_empty() {
        hash
    } else {
        format!("pending:{}:{hash}", missing.join(","))
    }
}
fn source_revision(c: &Compilation) -> String {
    let parts = c
        .inputs
        .sources
        .files()
        .iter()
        .flat_map(|s| {
            let path = c
                .module_paths
                .iter()
                .find(|(id, _)| *id == s.id)
                .map_or(s.path.as_str(), |(_, p)| p.as_str());
            [path.as_bytes(), s.text.as_bytes()]
        })
        .collect::<Vec<_>>();
    laser_core::revision_of(&parts)
}
fn generate(c: &Compilation, entry: &str, out: &mut Output<'_>) -> Option<Snapshot> {
    if c.errors() != 0 {
        c.diagnostics(out);
        return None;
    }
    let t = c.tables.as_ref()?;
    let result = fragment::check(&c.files, t, entry).and_then(|checked| {
        checked.lexer_contract()?;
        checked.print(
            &c.inputs.sources,
            fragment::Provenance {
                source: &source_revision(c),
                semantics: &fingerprint(&[
                    "../Core.lean",
                    "Fragment.lean",
                    "FragmentV1.lean",
                    "FragmentV1Eval.lean",
                    "FragmentV1Exec.lean",
                    "FragmentV1Check.lean",
                ]),
                relation: &fingerprint(&["FragmentV1Relation.lean"]),
                check_access: fs::read_to_string(
                    validator().join("Validator/Showcase/FragmentV1.lean"),
                )
                .is_ok_and(|s| s.contains("| checkAccess")),
            },
        )
    });
    match result {
        Ok(s) => Some(s),
        Err(ds) => {
            for d in ds {
                out.diagnostic(&d, &c.inputs.sources, &c.inputs.revision);
            }
            None
        }
    }
}

pub(crate) fn emit(
    path: &str,
    entry: &str,
    contract: &str,
    destination: &str,
    check: bool,
    out: &mut Output<'_>,
) -> Result<i32, String> {
    if contract != "lexer-v1" {
        return Err("fragment supports --contract lexer-v1 only".into());
    }
    let c = crate::lean::load(path)?;
    let Some(snapshot) = generate(&c, entry, out) else {
        return Ok(2);
    };
    let destination = Path::new(destination);
    let differences = if check {
        differences(&snapshot, destination)?
    } else {
        write(&snapshot, destination)?;
        vec![]
    };
    let mut r = record("fragment", &c.inputs.revision);
    r.set(
        "status",
        if differences.is_empty() {
            "ok"
        } else {
            "stale"
        },
    );
    r.set("functions", snapshot.functions);
    r.set("modules", snapshot.modules.len());
    r.set("directory", destination.to_string_lossy().as_ref());
    r.set(
        "outside",
        Json::Array(snapshot.outside.into_iter().map(Json::from).collect()),
    );
    r.set(
        "differences",
        Json::Array(differences.iter().cloned().map(Json::from).collect()),
    );
    out.emit(r);
    Ok(i32::from(!differences.is_empty()))
}

fn write(snapshot: &Snapshot, destination: &Path) -> Result<(), String> {
    fs::create_dir(destination).map_err(|e| {
        format!(
            "{}: {e}; fragment requires a new output directory",
            destination.display()
        )
    })?;
    let result = snapshot.modules.iter().try_for_each(|(name, text)| {
        fs::write(destination.join(name), text).map_err(|e| e.to_string())
    });
    if result.is_err() {
        let _ = fs::remove_dir_all(destination);
    }
    result
}
fn differences(snapshot: &Snapshot, destination: &Path) -> Result<Vec<String>, String> {
    let mut changes = vec![];
    for (name, expected) in &snapshot.modules {
        match fs::read_to_string(destination.join(name)) {
            Ok(actual) if actual == *expected => (),
            Ok(actual) => {
                let line = actual
                    .lines()
                    .zip(expected.lines())
                    .position(|(a, b)| a != b)
                    .map_or(
                        actual.lines().count().min(expected.lines().count()) + 1,
                        |i| i + 1,
                    );
                changes.push(format!("{name}:{line}: constructor snapshot differs"));
            }
            Err(e) => changes.push(format!("{name}: {e}")),
        }
    }
    for entry in fs::read_dir(destination).map_err(|e| format!("{}: {e}", destination.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".lean") && !snapshot.modules.contains_key(&name) {
            changes.push(format!("{name}: unexpected module"));
        }
    }
    changes.sort();
    Ok(changes)
}

pub(crate) fn verify(path: &str, out: &mut Output<'_>) -> Result<i32, String> {
    runner::verify(path, out)
}
