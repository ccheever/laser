impl Sources {
    fn unique_slice(&self, place: &Place) -> Option<&str> {
        let text = self.text(&place.file)?;
        let parsed = contract_syntax::parse(text).ok()?;
        let mut spans = Vec::new();
        for node in parsed
            .components
            .iter()
            .chain(&parsed.members)
            .flat_map(|component| Node::walk(&component.view))
        {
            if let Node::Use { span, .. } = node {
                let end = parsed.names.extents.get(span).unwrap_or(span);
                spans.extend([span.line, span.col, end.line, end.end_col]);
            }
        }
        k::ses_sources_unique(text.as_bytes(), place.start, place.end, &spans)
            .unwrap()
            .then(|| &text[place.start as usize..place.end as usize])
    }

    fn literal(&self, id: &str) -> Option<(Place, String)> {
        let mut found = None;
        for (name, _, text) in self.contracts() {
            let text = text?;
            let parsed = contract_syntax::parse(text).ok()?;
            for (span, attr) in test_ids(&parsed) {
                let literal = match &attr.value {
                    Expr::Str(s, _) => Some(s.as_bytes()),
                    _ => None,
                };
                let end = parsed.names.extents.get(&span).unwrap_or(&span);
                let mut dst = [0; 3];
                match k::ses_sources_anchor(
                    text.as_bytes(),
                    id.as_bytes(),
                    literal.unwrap_or_default(),
                    literal.is_some(),
                    found.is_some(),
                    span.line,
                    span.col,
                    span.end_col,
                    end.line,
                    end.end_col,
                    &mut dst,
                )
                .unwrap()
                {
                    0 => continue,
                    1 => {
                        let kind = &text[dst[0] as usize..dst[1] as usize];
                        found = Some((
                            Place {
                                file: name.into(),
                                start: dst[0],
                                end: dst[2],
                            },
                            kind.to_owned(),
                        ));
                    }
                    _ => return None,
                }
            }
        }
        found
    }
}
