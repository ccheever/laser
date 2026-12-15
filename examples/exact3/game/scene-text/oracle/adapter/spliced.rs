        let done = match request.value.as_deref() {
            Some(value) => (if verb==7 { crate::edit::splice(&files, at, value, Seeds::default()) }
                else { rewrite(desc, &files, at, value) }).map(|r| {
                change(1, at, &files[r.file].0, &r.text, r.was.as_deref(), r.span, "", &[])
            }),
            None => value_at(&files, at).map(|(f, was)| {
                change(0, at, &files[f].0, "", was.as_deref(), (0,0), "", &[])
            }),
        };
