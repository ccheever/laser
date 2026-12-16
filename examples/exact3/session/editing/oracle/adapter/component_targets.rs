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
        let mut heap = vec![0; 128];
        for request in dst.chunks_exact(6) {
            let call = ComponentUsesId(request[1]);
            let site = self.map.component_use(call);
            let args = site
                .and_then(|(path, (head, _))| calls.get(path, head))
                .map(|(_, args)| args)
                .unwrap_or_default();
            let (keys, data) = edit_arguments(args);
            let value = edit_static_id(&words, &bytes, request[0], call.0, &mut heap);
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
                value.unwrap_or_default(),
                value.is_some(),
                site.is_some(),
            )
            .unwrap();
            let bucket = match result as u32 {
                0 => continue,
                1 => &mut targets.literal,
                2 => &mut targets.computed,
                _ => unreachable!(),
            };
            let (path, (head, end)) = site.unwrap();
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
