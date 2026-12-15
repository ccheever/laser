    let file=entry.file_name().and_then(|name|name.to_str()).unwrap_or_default();
    let layout_warnings=lowered_warnings.into_iter().filter_map(|w| {
        let text=crate::embed_build::render(|dst| {
            publication::web_publication_layout_warning(file.as_bytes(),w.id.as_bytes(),
                w.message.as_bytes(),w.span.line as u64,w.span.col as u64,dst).unwrap()
        });
        (!text.is_empty()).then_some(text)
    }).collect();
