        let tabpanel = page.covered && page.split_style.is_empty() && output::plan_has_tabpanel(&plan);
        let root_css = embed_build::render(|dst| publication::web_publication_route_css(
            root_css.as_bytes(), layout_css.as_bytes(), page.split_style.as_bytes(), fonts.as_bytes(),
            scheme.unwrap_or_default().as_bytes(), page.covered, tabpanel, scheme.is_some(), dst,
        ).unwrap());
