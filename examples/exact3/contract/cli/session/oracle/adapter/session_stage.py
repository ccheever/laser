"""Convert only the public SDK shapes required by the unchanged driver."""
def body(source,name,code):
    start=source.index(' {\n',source.index('fn '+name))+2
    end=source.index('\n    }',start)
    return source[:start]+'\n'+code+source[end:]


def adapt_session(s,here):
    s=s.replace('observed_paths: Option<Vec<PathBuf>>','observed_paths: Observations')
    s=s.replace('contract_overlays: BTreeMap<PathBuf, Arc<str>>','contract_overlays: Overlays')
    s=s.replace('design_overlay: Option<(PathBuf, Arc<str>)>,','design_overlay: Overlays,')
    s=body(s,'observe_source_paths','''        let frame=self.observed_paths.begin();
        let result=compile(self);
        (result,self.observed_paths.finish(frame))''')
    s=body(s,'record_input_lookup','        self.observed_paths.record(path);')
    s=body(s,'set_contract_overlay(','''        let raw=path.into();
        self.contract_overlays.put(&raw,&contract_key(&raw),&text.into());''')
    s=body(s,'set_design_overlay(','''        self.design_overlay.clear();
        if let Some((p,t))=overlay {
            let key=design_key(&p);
            self.design_overlay.put(&key,&key,&t);
        }''')
    s=body(s,'design_overlay(','''        let key=design_key(path);
        self.design_overlay.get(&key,&key)''')
    s=body(s,'contract_overlay(','''        self.contract_overlays.get(path,&contract_key(path))''')
    s=body(s,'with_cx<','''        self.with_view(None,f)
    }

    fn with_view<R>(&mut self, view: Option<&Overlays>, f:impl FnOnce(&mut CompileCx<'_>)->R)->R {
        let mut paths=Vec::new();
        let mut cx=CompileCx {
            contract_overlays:view.unwrap_or(&self.contract_overlays).pairs().collect(),
            design_overlay:self.design_overlay.pairs().next(),
            policy:self.workspace_policy.as_ref().map(ActivePolicy::from_policy),
            cache:Some(&mut self.cache),
            observed_paths:(self.observed_paths.store.generation!=0).then_some(&mut paths),
            ..CompileCx::empty()
        };
        let result=f(&mut cx);
        let design=cx.design_overlay.take();
        drop(cx);
        self.design_overlay.clear();
        if let Some((key,text))=design { self.design_overlay.put(&key,&key,&text); }
        for p in paths { self.observed_paths.record(&p); }
        result''')
    s=body(s,'check_path_source_with_overlays(','''        let mut view=self.contract_overlays.snapshot();
        for (p,t) in extra_overlays { view.put(p,&contract_key(p),t); }
        self.with_view(Some(&view),|cx| crate::edits::check_path_source_in(cx,path,src))''')
    # The callback inputs now come from the session requests.
    for name,flag in [('compile_path_all','mapped'),
                      ('compile_path_mapped_with_omissions','development_provenance'),
                      ('compile_path_mapped_with_omissions_and_warnings','development_provenance')]:
        start=s.index('        self.with_cx',s.index('fn '+name+'('))
        prefix=f'''        let mut request=k::CliRequest::default();
        assert_eq!(k::cli_compile_session_{name}(&mut request,0,{flag}).unwrap(),4);
        let {flag}=request.flags & 1 != 0;
'''
        s=s[:start]+prefix+s[start:]
    s=s.replace('                Some(warnings),','                (request.flags & 2 != 0).then_some(warnings),')
    s=s.replace('            cx.diagnostic_sources = Some(BTreeMap::new());','''            let mut request=k::CliRequest::default();
            assert_eq!(k::cli_compile_session_check_target(&mut request,0,target.unwrap_or("").as_bytes()).unwrap(),4);
            cx.diagnostic_sources = (request.flags & 2 != 0).then(BTreeMap::new);''')
    s=s.replace('target != Some("android"),','request.flags & 4 != 0,')
    s=body(s,'source_graph(','''        let mut request=k::CliRequest::default();
        assert_eq!(k::cli_compile_session_source_graph(&mut request,0).unwrap(),4);
        let base=self.source_graph_base(path);
        let reply=k::CliCompletion {sequence:request.sequence,errno:u32::from(base.is_err()),..Default::default()};
        match k::cli_session_resume(&mut request,&reply).unwrap().status {
            4 => base.ok().unwrap().tail(),
            1 => base.err().unwrap(),
            _ => unreachable!(),
        }''')
    return s+(here/'views.rs').read_text()
