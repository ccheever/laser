        // Run the exact same inputs with short pages and no single-loan shortcut.
        assert_eq!(paged_diff::unified(&path, "", &b),
                   diff::unified(&path, "", &b), "{i} one-sided {b:?}");
        assert_eq!(paged_diff::unified(&path, &source, &b),
                   diff::unified(&path, &source, &b), "{i} {path:?} {source:?} {b:?}");
        assert_eq!(paged_excerpt::quoted(&source, line, col, end),
                   original::quoted(&source, line, col, end), "{i} {source:?} {line} {col} {end}");
        assert_eq!(paged_excerpt::excerpt_with(&overlay_error, |_| Some(source.clone())),
                   original::excerpt_with(&overlay_error, |_| Some(source.clone())), "{i} {source:?}");
        assert_eq!(paged_excerpt::cap_diagnostics(paged_rows.clone()),
                   contract::cap_diagnostics(paged_rows), "{i} {bytes:?} {altered:?}");
