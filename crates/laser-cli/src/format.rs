use crate::{
    backend,
    commands::Compilation,
    output::{Output, record},
};

pub(crate) fn execute(paths: &[String], check: bool, out: &mut Output<'_>) -> Result<i32, String> {
    let mut c = Compilation::load(paths, false)?;
    c.diagnostics(out);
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
        assign_forms(file);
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
        let printed = match backend::call("canonical printer", || laser_syntax::print_file(file)) {
            Ok(text) => text,
            Err(message) => {
                let d = laser_core::Diagnostic::error("E_UNSUPPORTED", file.span, message);
                out.diagnostic(&d, &c.inputs.sources, &c.inputs.revision);
                failed = true;
                continue;
            }
        };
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

// LANE-STUB: replace with laser_syntax::assign_forms when the syntax lane lands.
// @ref LLP 0001.018#32-lexical-structure-and-grammar — canonical records expose their profile default
fn assign_forms(file: &mut laser_syntax::ast::File) {
    use laser_syntax::ast::*;
    fn items(declarations: &mut [Item], default: Form) {
        for item in declarations {
            match &mut item.kind {
                ItemKind::Type(t) if matches!(t.def, TypeDef::Record(_)) => {
                    t.form.get_or_insert(default);
                }
                ItemKind::Impl(i) => {
                    for member in &mut i.items {
                        if let ImplItem::Fn(i) | ImplItem::Type(i) = member {
                            items_one(i, default);
                        }
                    }
                }
                ItemKind::Trait(t) => {
                    for member in &mut t.items {
                        if let TraitItem::Fn(i) | TraitItem::Type(i) = member {
                            items_one(i, default);
                        }
                    }
                }
                ItemKind::Resource(r) => items(&mut r.signatures, default),
                _ => (),
            }
        }
    }
    fn items_one(item: &mut Item, default: Form) {
        items(std::slice::from_mut(item), default);
    }
    let systems = file.profile.as_ref().is_some_and(|attr| {
        attr.args
            .iter()
            .any(|arg| matches!(arg, AttrArg::Ident(i) if i.name == "systems"))
    });
    items(
        &mut file.items,
        if systems { Form::Value } else { Form::Object },
    );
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
    if c.errors() != 0 {
        return Ok(1);
    }
    let file = &mut c.files[0];
    let assigned = laser_syntax::assign_ids(file, path);
    assign_forms(file);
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
    let printed = backend::call("canonical printer", || laser_syntax::print_file(file))?;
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
