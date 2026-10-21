use crate::{
    backend,
    commands::Compilation,
    output::{Output, record},
};

pub(crate) fn execute(paths: &[String], check: bool, out: &mut Output<'_>) -> Result<i32, String> {
    let mut c = Compilation::load(paths, false)?;
    c.diagnostics(out);
    let rewritten_sources = crate::format_read::apply(&mut c);
    let mut failed = c.errors() != 0;
    let mut write_errors = Vec::new();
    for file in &mut c.files {
        if c.parse_diags
            .items
            .iter()
            .any(|d| d.is_error() && d.span.file == file.file)
        {
            continue;
        }
        let source = c.inputs.sources.get(file.file);
        // @ref LLP 0001.002#32-stable-identities-and-layout — syntax owns identity assignment
        let count = laser_syntax::assign_ids(file, &source.path);
        laser_syntax::assign_forms(file);
        let duplicates = laser_syntax::duplicate_ids(file);
        if !duplicates.is_empty() {
            for (span, id) in duplicates {
                out.diagnostic(
                    &laser_core::Diagnostic::error(
                        "E_IDENTITY_DUPLICATE",
                        span,
                        format!("duplicate identity `{id}`"),
                    ),
                    &c.inputs.sources,
                    &c.inputs.revision,
                );
            }
            failed = true;
            continue;
        }
        let printed = match backend::call("canonical printer", || {
            laser_syntax::print_file_with_source(
                file,
                rewritten_sources.get(&file.file).unwrap_or(&source.text),
            )
        }) {
            Ok(text) => text,
            Err(message) => {
                let d = laser_core::Diagnostic::error("E_UNSUPPORTED", file.span, message);
                out.diagnostic(&d, &c.inputs.sources, &c.inputs.revision);
                failed = true;
                continue;
            }
        };
        let printed = with_fixture_header(&source.text, printed);
        let changed = printed != source.text;
        if changed && !check {
            if let Err(error) = std::fs::write(&c.inputs.paths[file.file.0 as usize], printed) {
                write_errors.push(format!("{}: {error}", source.path));
                continue;
            }
        }
        failed |= check && changed;
        let mut r = record("fmt", &c.inputs.revision);
        r.set("file", source.path.as_str());
        r.set("changed", changed);
        r.set("ids_assigned", count);
        out.emit(r);
    }
    if write_errors.is_empty() {
        Ok(i32::from(failed))
    } else {
        Err(write_errors.join("\n"))
    }
}

// @ref LLP 0001.002#3-modules-packages-and-visibility — materialization preserves existing item identities
pub(crate) fn package(path: &str, out: &mut Output<'_>) -> Result<i32, String> {
    use std::{fs, path::Path};
    let source_path = Path::new(path);
    if !source_path.is_file() || source_path.extension().is_none_or(|e| e != "lsr") {
        return Err("fmt --package requires one .lsr file".into());
    }
    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid script name")?;
    let directory = source_path.with_extension("");
    if fs::symlink_metadata(&directory).is_ok() {
        return Err(format!(
            "{}: package directory already exists",
            directory.display()
        ));
    }
    let mut c = Compilation::load(&[path.into()], false)?;
    c.diagnostics(out);
    let rewritten_sources = crate::format_read::apply(&mut c);
    if c.errors() != 0 {
        return Ok(1);
    }
    let file = &mut c.files[0];
    let assigned = laser_syntax::assign_ids(file, path);
    laser_syntax::assign_forms(file);
    let duplicates = laser_syntax::duplicate_ids(file);
    if !duplicates.is_empty() {
        for (span, id) in duplicates {
            out.diagnostic(
                &laser_core::Diagnostic::error(
                    "E_IDENTITY_DUPLICATE",
                    span,
                    format!("duplicate identity `{id}`"),
                ),
                &c.inputs.sources,
                &c.inputs.revision,
            );
        }
        return Ok(1);
    }
    let printed = backend::call("canonical printer", || {
        laser_syntax::print_file_with_source(
            file,
            rewritten_sources
                .get(&file.file)
                .unwrap_or(&c.inputs.sources.get(file.file).text),
        )
    })?;
    let printed = with_fixture_header(&c.inputs.sources.get(file.file).text, printed);
    let systems = file.profile.as_ref().is_some_and(|a| {
        a.args
            .iter()
            .any(|arg| matches!(arg, laser_syntax::ast::AttrArg::Ident(i) if i.name == "systems"))
    });
    let mut manifest = laser_core::Json::object();
    manifest.set("name", stem);
    let mut laser = laser_core::Json::object();
    laser.set("edition", "2026");
    laser.set("profile", if systems { "systems" } else { "portable" });
    manifest.set("laser", laser);
    fs::create_dir(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    let destination = directory.join(format!("{stem}.lsr"));
    let result = (|| -> std::io::Result<()> {
        fs::write(
            directory.join("package.json"),
            format!("{}\n", manifest.to_string_compact()),
        )?;
        fs::write(&destination, printed)?;
        fs::remove_file(source_path)
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(directory.join("package.json"));
        let _ = fs::remove_file(&destination);
        let _ = fs::remove_dir(&directory);
        return Err(format!("{path}: {error}"));
    }
    let mut r = record("fmt", &c.inputs.revision);
    r.set("file", destination.to_string_lossy().as_ref());
    r.set("package", directory.to_string_lossy().as_ref());
    r.set("changed", true);
    r.set("ids_assigned", assigned);
    out.emit(r);
    Ok(0)
}

fn with_fixture_header(source: &str, printed: String) -> String {
    // The syntax AST deliberately omits ordinary comments. Fixture directives
    // belong to the CLI runner, and losing them would destroy the test oracle.
    let header = source
        .lines()
        .take_while(|line| line.starts_with("//!") || line.trim().is_empty())
        .filter(|line| line.starts_with("//!"))
        .collect::<Vec<_>>();
    if header.is_empty() {
        printed
    } else {
        format!("{}\n\n{printed}", header.join("\n"))
    }
}
