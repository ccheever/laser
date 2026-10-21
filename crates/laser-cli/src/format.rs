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
