impl Compiled<'_> {
    pub(super) fn component_targets(
        &self,
        calls: &Calls<'_>,
        files: &SourceFiles<'_>,
        id: &str,
        slots: &IdSlots,
        targets: &mut Targets,
    ) {
        let (words, bytes) = edit_views(self.plan);
        let derives = edit_derives(self.plan);
        let input = EditSites::new(self, files);
        let mut views = vec![0; 64];
        let mut dst = vec![0; 48];
        loop {
            let code = k::ses_edit_candidates(
                &words,
                &input.nodes,
                &input.authored,
                &bytes,
                &input.expr,
                id.as_bytes(),
                &mut views,
                &mut dst,
            )
            .unwrap();
            let short = match code {
                -2 => &mut views,
                -3 => &mut dst,
                n => {
                    dst.truncate(n.try_into().unwrap());
                    break;
                }
            };
            assert!(short.len() < u32::MAX as usize);
            short.resize(short.len().saturating_mul(2).min(u32::MAX as usize), 0);
        }
        let resolver = UseViews::new(self.plan);
        for request in dst.chunks_exact(6) {
            let call = ComponentUsesId(request[1]);
            let Some((path, (head, end))) = self.map.component_use(call) else {
                continue;
            };
            let args = calls
                .get(path, head)
                .map(|(_, args)| args)
                .unwrap_or_default();
            let (keys, data) = edit_arguments(args);
            let value = resolver
                .resolve(NodesId(request[0]), Some(call))
                .unwrap()
                .test_id();
            let result = k::ses_edit_component_target(
                &words,
                &derives,
                &slots.rows,
                request,
                &keys,
                &bytes,
                &slots.text,
                &data,
                id.as_bytes(),
                value.as_deref().unwrap_or_default().as_bytes(),
                value.is_some(),
            )
            .unwrap();
            let bucket = match result as u32 {
                0 => continue,
                1 => &mut targets.literal,
                2 => &mut targets.computed,
                _ => unreachable!(),
            };
            let at = match (result >> 32) as usize {
                0 => head,
                n => args[n - 1].value.span(),
            };
            let argument = (request[2] != u32::MAX).then(|| {
                let start = request[2] as usize;
                (
                    std::str::from_utf8(&bytes[start..start + request[3] as usize])
                        .unwrap()
                        .to_owned(),
                    end,
                )
            });
            bucket.push(Target {
                path: path.to_owned(),
                head,
                at,
                component: Some((request[0] as usize, call)),
                argument,
            });
        }
    }
}
