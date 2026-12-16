impl SourceMap {
    /// Resolve the measured node and its caller spans.
    pub fn bake_error(&self, error: &BakeError) -> CompileError {
        let (id, message, site) = match error {
            BakeError::Lint { id, message, site } => (*id, message.clone(), *site),
            BakeError::Runner(_) => ("bake-runner", error.to_string(), None),
        };
        let owners = self
            .sites
            .nodes
            .iter()
            .map(|n| n.instance)
            .collect::<Vec<_>>();
        let inst = self
            .sites
            .instances
            .iter()
            .flat_map(|item| {
                [
                    item.parent.unwrap_or(u32::MAX),
                    item.span.map_or(u32::MAX, |_| 0),
                ]
            })
            .collect::<Vec<_>>();
        let mut dst = vec![0; 1 + self.sites.instances.len()];
        let n =
            cli_k::cli_loc_bake(site.map_or(u32::MAX, |v| v.0), &owners, &inst, &mut dst).unwrap();
        let node = self.sites.nodes.get(dst[0] as usize);
        let related = dst[1..usize::try_from(n).unwrap()]
            .iter()
            .map(|&i| {
                let call = &self.sites.instances[i as usize];
                let span = call.span.unwrap();
                let mut text = vec![0; call.component.len() + 32];
                let len =
                    cli_k::cli_loc_related_note(call.component.as_bytes(), &mut text).unwrap();
                text.truncate(len.try_into().unwrap());
                RelatedLocation {
                    span,
                    file: Some(self.sources.path(span).into()),
                    note: String::from_utf8(text).unwrap(),
                }
            })
            .collect::<Box<[_]>>();
        loc_errors(
            &[CompileError {
                pass: "bake",
                id: id.into(),
                message,
                span: node.map_or_else(Span::default, |n| n.span),
                file: node.map(|n| self.sources.path(n.span).into()),
                related,
            }],
            true,
        )
        .remove(0)
    }
}
