"""Convert only the public SDK shapes required by the unchanged driver."""
def body(source,name,code):
    start=source.index(' {\n',source.index('fn '+name))+2
    end=source.index('\n    }',start)
    return source[:start]+'\n'+code+source[end:]


def adapt_session(s,here):
    s=s.replace('observed_paths: Option<Vec<PathBuf>>','observed_paths: Observations')
    s=s.replace('contract_overlays: BTreeMap<PathBuf, Arc<str>>','contract_overlays: Overlays')
    s=s.replace('design_overlay: Option<(PathBuf, Arc<str>)>,','design_overlay: Overlays,')
    s=s.replace('#[derive(Default)]\npub struct CompileSession {','pub struct CompileSession {\n    state: k::CliCompileSession,\n    checked_generation: u32,')
    s=s.replace('retained: Option<Kept>,','retained: [Option<Kept>;1],')
    s=body(s,'retained(','''        let row=self.retained[0].as_ref().map(|kept| kept.row);
        let slot=k::cli_session_kept_slot(&self.state,row.as_slice(),false).unwrap();
        (slot!=u32::MAX).then(|| self.retained[slot as usize].as_ref().unwrap())''')
    s=body(s,'retained_mut(','''        let slot=k::cli_session_kept_slot(&self.state,&[],true).unwrap();
        &mut self.retained[slot as usize]''')
    s=body(s,'with_workspace_policy(','''        let mut session=Self::default();
        session.set_workspace_policy(Some(policy));
        session''')
    s=body(s,'set_workspace_policy(','''        let id=policy.as_ref().map_or(u32::MAX, |_|0);
        let previous=k::cli_compile_session_set_workspace_policy(&mut self.state,id).unwrap();
        assert_eq!(previous,self.workspace_policy.as_ref().map_or(u32::MAX, |_|0));
        self.workspace_policy=policy;''')
    s=body(s,'workspace_policy(','''        (k::cli_compile_session_workspace_policy(&self.state).unwrap()!=u32::MAX)
            .then(|| self.workspace_policy.as_ref().unwrap())''')
    s=body(s,'set_contract_overlays<','''        let mut bytes=Vec::new();
        let mut ends=vec![0];
        for (p,t) in overlays {
            let raw:PathBuf=p.into();
            let key=contract_key(&raw);
            let text:Arc<str>=t.into();
            for src in [raw.as_os_str().as_bytes(),key.as_os_str().as_bytes(),text.as_bytes()] {
                bytes.extend_from_slice(src);
                ends.push(bytes.len().try_into().unwrap());
            }
        }
        self.contract_overlays=replace_view(&mut self.state,&ends,&bytes);''')
    s=body(s,'clear_contract_overlays(','''        assert!(k::cli_scope_clear(&mut self.state).unwrap());
        self.contract_overlays.clear();''')
    s=body(s,'observe_source_paths','''        let frame=self.observed_paths.begin();
        let result=compile(self);
        (result,self.observed_paths.finish(frame))''')
    s=body(s,'record_input_lookup','        self.observed_paths.record(path);')
    s=body(s,'set_contract_overlay(','''        let raw=path.into();
        self.contract_overlays.put(&raw,&contract_key(&raw),&text.into());''')
    s=body(s,'set_design_overlay(','''        assert!(k::cli_scope_design(&mut self.state,overlay.is_some()).unwrap());
        self.design_overlay.clear();
        if self.state.design_overlay!=u32::MAX {
            let (p,t)=overlay.unwrap();
            let key=design_key(&p);
            self.design_overlay.put(&key,&key,&t);
        }''')
    s=body(s,'design_overlay(','''        let key=design_key(path);
        self.design_overlay.get(&key,&key)''')
    s=body(s,'contract_overlay(','''        self.contract_overlays.get(path,&contract_key(path))''')
    s=body(s,'with_cx<','        self.with_view(None,f)')
    s=body(s,'compile_path(','''        let mut request=k::CliRequest::default();
        assert_eq!(k::cli_compile_session_compile_path(&mut request,0).unwrap(),4);
        self.run_path(request,path,1).map(|(p,_)|p).map_err(|errors| {
            let first=k::cli_driver_error(errors.len().try_into().unwrap()).unwrap();
            errors.into_iter().nth(first as usize).unwrap()
        })''')
    s=body(s,'compile_path_all(','''        let mut request=k::CliRequest::default();
        assert_eq!(k::cli_compile_session_compile_path_all(&mut request,0,mapped).unwrap(),4);
        self.run_path(request,path,3)''')
    s=body(s,'check_path_source_with_overlays(','''        let mut view=self.contract_overlays.snapshot();
        for (p,t) in extra_overlays { view.put(p,&contract_key(p),t); }
        let mut request=k::CliRequest::default();
        assert_eq!(k::cli_compile_session_check_path_source(&mut request,0).unwrap(),4);
        self.with_request(request,Some(&view),|cx| crate::edits::check_path_source_in(cx,path,src))''')
    # The callback inputs now come from the session requests.
    for name,flag in [('compile_path_mapped_with_omissions','development_provenance'),
                      ('compile_path_mapped_with_omissions_and_warnings','development_provenance')]:
        start=s.index('        self.with_cx',s.index('fn '+name+'('))
        prefix=f'''        let mut request=k::CliRequest::default();
        assert_eq!(k::cli_compile_session_{name}(&mut request,0,{flag}).unwrap(),4);
        let {flag}=request.flags & 1 != 0;
'''
        s=s[:start]+prefix+s[start:].replace('self.with_cx(', 'self.with_request(request,None,',1)
    s=s.replace('                Some(warnings),','                (request.flags & 2 != 0).then_some(warnings),')
    s=s.replace('''        self.with_cx(|cx| {
            cx.diagnostic_sources = Some(BTreeMap::new());''','''        let mut request=k::CliRequest::default();
        assert_eq!(k::cli_compile_session_check_target(&mut request,0,target.unwrap_or("").as_bytes()).unwrap(),4);
        self.with_request(request,None,|cx| {
            cx.diagnostic_sources = (request.flags & 2 != 0).then(BTreeMap::new);''')
    for name in ('compile_path_mapped','compile_path_ported_for_target','compile_path_ported',
                 'compile_path_for_build','source_graph_base','params_of','edit_design_token',
                 'retention_build','check_path_reusing','symbols_json','editor_symbols_json','check_path_source'):
        start=s.index('        self.with_cx(',s.index('fn '+name+'('))
        stop=',stop as u32' if name=='check_path_reusing' else ''
        prefix=f'''        let mut request=k::CliRequest::default();
        assert_eq!(k::cli_compile_session_{name}(&mut request,0{stop}).unwrap(),4);
'''
        s=s[:start]+prefix+s[start:].replace('self.with_cx(', 'self.with_request(request,None,',1)
    for value in ('true','false'):
        s=s.replace('symbols_in(cx, path, name, '+value+')','symbols_in(cx, path, name, request.flags & 1 != 0)')
    s=s.replace('cx, path, true, profile,','cx, path, request.flags & 1 != 0, profile,')
    s=s.replace('target != Some("android"),','request.flags & 4 != 0,')
    s=body(s,'source_graph(','''        let mut request=k::CliRequest::default();
        assert_eq!(k::cli_compile_session_source_graph(&mut request,0).unwrap(),4);
        let base=self.source_graph_base(path);
        let reply=k::CliCompletion {sequence:request.sequence,errno:u32::from(base.is_err()),..Default::default()};
        match k::cli_graph_finish(&mut request,&reply).unwrap().status {
            4 => base.ok().unwrap().tail(),
            1 => base.err().unwrap(),
            _ => unreachable!(),
        }''')
    return s+(here/'views.rs').read_text()+(here/'scope.rs').read_text()
