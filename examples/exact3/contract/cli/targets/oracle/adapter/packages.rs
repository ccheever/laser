    let input = transport::packages(manifest, target, used, saved, complete);
    let data = crate::targets_binding::write(&input, cli_k::cli_check_packages);
    let mut fields = crate::targets_binding::Fields(&data);
    while !fields.0.is_empty() {
        issues.diagnostics.push(PreflightDiagnostic {
            code: fields.read(),
            file: issues.path.to_owned(),
            pointer: fields.read(),
            remedy: fields.read(),
            name: Some(fields.read()),
        });
    }
