impl Default for CompileSession {
    fn default() -> Self {
        let mut state = k::cli_compile_session_new(0, 0).unwrap();
        assert_eq!(
            k::cli_compile_session_retained_mut(&mut state, 0).unwrap(),
            u32::MAX
        );
        Self {
            state,
            checked_generation: 0,
            observed_paths: Default::default(),
            contract_overlays: Default::default(),
            design_overlay: Default::default(),
            workspace_policy: None,
            retained: [None],
            cache: Default::default(),
        }
    }
}

impl CompileSession {
    fn with_view<R>(
        &mut self,
        view: Option<&Overlays>,
        f: impl FnOnce(&mut CompileCx<'_>) -> R,
    ) -> R {
        let mut request = k::CliRequest::default();
        assert_eq!(
            k::cli_compile_session_compile_path(&mut request, 0).unwrap(),
            4
        );
        self.with_request(request, view, f)
    }

    fn with_request<R>(
        &mut self,
        request: k::CliRequest,
        view: Option<&Overlays>,
        f: impl FnOnce(&mut CompileCx<'_>) -> R,
    ) -> R {
        let mut active = k::CliActivePolicy::default();
        let policy = k::CliWorkspacePolicy {
            root: self.state.workspace_policy,
            max_file_bytes: self
                .workspace_policy
                .as_ref()
                .map_or(0, |p| p.max_file_bytes() as u64),
            max_total_read_bytes: self
                .workspace_policy
                .as_ref()
                .map_or(0, |p| p.max_total_read_bytes() as u64),
        };
        let mut call = k::cli_scope_open(
            &mut self.state,
            &policy,
            self.observed_paths.store.generation != 0,
            &request,
            &mut active,
        )
        .unwrap();
        assert!(call.open);
        let mut paths = Vec::new();
        let mut cx = CompileCx {
            checked_generation: self.checked_generation,
            contract_overlays: view.unwrap_or(&self.contract_overlays).pairs().collect(),
            design_overlay: (call.context.design_overlay != u32::MAX)
                .then(|| self.design_overlay.pairs().next().unwrap()),
            policy: (call.context.policy != u32::MAX).then(|| ActivePolicy {
                root: self.workspace_policy.as_ref().unwrap().root().to_owned(),
                max_file_bytes: active.max_file_bytes as usize,
                max_total_read_bytes: active.max_total_read_bytes as usize,
                total_read_bytes: active.total_read_bytes as usize,
            }),
            cache: (call.context.cache != u32::MAX).then_some(&mut self.cache),
            observed_paths: (call.context.observed_paths != u32::MAX).then_some(&mut paths),
            ..CompileCx::empty()
        };
        let result = f(&mut cx);
        self.checked_generation = cx.checked_generation;
        if let Some(policy) = &cx.policy {
            active.total_read_bytes = policy.total_read_bytes as u64;
        }
        let design = cx.design_overlay.take();
        drop(cx);
        let mut next = self.state;
        assert!(k::cli_scope_design(&mut next, design.is_some()).unwrap());
        call.context.design_overlay = next.design_overlay;
        let reply = k::CliCompletion {
            sequence: request.sequence,
            ..Default::default()
        };
        assert_eq!(
            k::cli_scope_finish(&mut call, &mut self.state, &active, &reply)
                .unwrap()
                .status,
            0
        );
        assert!(!call.open);
        if self.state.design_overlay == u32::MAX {
            self.design_overlay.clear();
        } else {
            let (key, text) = design.unwrap();
            if self.design_overlay.get(&key, &key) != Some(&text) {
                self.design_overlay.clear();
                self.design_overlay.put(&key, &key, &text);
            }
        }
        for p in paths {
            self.observed_paths.record(&p);
        }
        result
    }

    fn run_path(
        &mut self,
        request: k::CliRequest,
        path: &Path,
        kind: u32,
    ) -> Result<(Plan, Option<SourceMap>), Vec<CompileError>> {
        self.with_request(request, None, |cx| {
            let mut turn = k::cli_driver_start(kind, request.flags & 1 != 0).unwrap();
            assert_eq!(turn.stage, 10);
            let read = crate::read_source_in(cx, path);
            assert!(k::cli_driver_step(&mut turn, 10, read.is_err().into(), false).unwrap());
            if turn.stage == 1 {
                return Err(vec![read.err().unwrap()]);
            }
            assert_eq!(turn.stage, 11);
            let output = crate::compile_path_output_in(cx, path, &read.unwrap(), turn.mapped);
            let count = output
                .as_ref()
                .err()
                .map_or(0, |v| v.len().try_into().unwrap());
            let mapped = output.as_ref().is_ok_and(|(_, m)| m.is_some());
            assert!(k::cli_driver_step(&mut turn, 11, count, mapped).unwrap());
            match turn.stage {
                0 => {
                    let (plan, map) = output.ok().unwrap();
                    Ok((plan, (turn.map != u32::MAX).then(|| map.unwrap())))
                }
                1 => Err(output
                    .err()
                    .unwrap()
                    .into_iter()
                    .take(turn.errors as usize)
                    .collect()),
                _ => unreachable!(),
            }
        })
    }
}
