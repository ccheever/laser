import re
def route(raw,base):
    raw=raw.replace("use exact_static_web::sdui::stream::sha256_b64;","")
    raw=raw[:raw.index("fn inject_demo_assets(")]+raw[raw.index("fn collect_files("):]
    raw=raw[:raw.index("fn read_request(")]+(base/"request.rs").read_text()+raw[raw.index("fn handle_app_client("):]
    raw=raw[:raw.index("fn write_http_chunk(")]+(base/"transport.rs").read_text()+raw[raw.index("fn repo_root("):]
    i=raw.index('    if path == "/api/meta"')
    raw=raw[:i]+'''    let route=route::ss_route(path.as_bytes(),method.as_bytes(),false).unwrap();
    let (section,wants_stream,client_epoch,client_skel,client_last_seq)=negotiation(&query,&headers);
'''+raw[i:]
    for idx,pattern in enumerate(re.findall(r'    if (path == "/api/[^\n]+?) \{',raw)):
        raw=raw.replace('    if '+pattern+' {','    if route=='+str(idx+1)+' {')
    raw=raw.replace('if path == "/artifact/pendulum"', 'if route::ss_route(path.as_bytes(),_method.as_bytes(),true).unwrap()==10')
    i=raw.index("        let section = match query.get(")
    raw=raw[:i]+raw[raw.index('        if wants_stream {',i):]
    i=raw.index("        let section = match query.get(")
    raw=raw[:i]+'''        let client_last_seq=client_last_seq.unwrap_or(0);
'''+raw[raw.index('        let sub = ctx',i):]
    i=raw.index("        let clean_sec = match query.get(")
    raw=raw[:i]+'''        let clean_sec=section;
'''+raw[raw.index('        let name = query',i):]
    i=raw.index("        let wants_stream = headers")
    raw=raw[:i]+raw[raw.index("        // Hold DemoState",i):]
    i=raw.index("            st.revision += 1;")
    raw=raw[:i]+'''            let mut state=[st.revision,st.server_clicks,st.include_unknown as u32];
            let decision=route::ss_action_step(name.as_bytes(),env!("CARGO_PROFILE_TEST_OVERFLOW_CHECKS")=="true",&mut state).unwrap();
            assert_ne!(decision,0);
            st.revision=state[0];
            st.server_clicks=state[1];
            st.include_unknown=state[2]!=0;
            if decision==3{panic!("attempt to add with overflow");}
'''+raw[raw.index("            let (summary_text, island_note)",i):]
    raw=raw.replace('if name == "toggle_unknown"','if decision==2')
    i=raw.index("            match sub.rx.recv_timeout")
    raw=raw[:i]+'''            let event=sub.rx.recv_timeout(Duration::from_secs(15));
            let tag=match &event{Ok(_)=>0,Err(RecvTimeoutError::Timeout)=>1,Err(RecvTimeoutError::Disconnected)=>2};
            let result=match route::ss_stream_step(tag,false).unwrap(){
                1=>write_http_chunk(&mut stream,&event.unwrap()),
                2=>write_http_chunk(&mut stream,&KEEPALIVE_PING),
                3=>{let _=stream.write_all(b"0\\r\\n\\r\\n");let _=stream.flush();break;},
                _=>break,
            };
            if route::ss_stream_step(tag,result.is_err()).unwrap()==0{break;}
'''+raw[raw.index("        }\n        return;\n    }",i):]
    raw=raw[:raw.index("    let mut port: u16")]+"""
    let (app_listener,sandbox_listener,actual_port,actual_sandbox_port,display_host)=listeners();
"""+raw[raw.index("    let root = repo_root();"):]
    i=raw.index("    let built_tmp = tempfile::tempdir()")
    raw=raw[:i]+"""    let (built_tmp,site_files,csp_policies)=stage_site(&app_dir,&display_host,actual_port);
"""+raw[raw.index("    let artifact_html = Arc::new",i):]
    i=raw.index("        let ct = if rel.ends_with")
    raw=raw[:i]+"""        let mut mime=[0;64];
        let tag=route::ss_static_type(rel.as_bytes(),&mut mime).unwrap();
        let ct=std::str::from_utf8(&mime[..tag as u32 as usize]).unwrap();
        if let Some(base_csp) = ctx.csp_policies.get(rel) {
            let base_csp=std::str::from_utf8(base_csp).unwrap();
            let csp=if tag>>32==1{rewrite(base_csp,&sandbox_origin,0,true)}else{base_csp.to_owned()};
"""+raw[raw.index("            write_response(",i):]
    for listener in ("sandbox_listener","app_listener"):
        start=raw.index("for incoming in "+listener+".incoming().flatten() {")
        end=raw.index("}",start)
        raw=raw[:start]+raw[start:end].replace("for incoming in "+listener+".incoming().flatten() {","serve("+listener+",|incoming|{")+"});"+raw[end+1:]
    raw=raw.replace("site_files: BTreeMap<String, Vec<u8>>","site_files: SiteTable").replace("csp_policies: BTreeMap<String, String>","csp_policies: SiteTable")
    raw=raw.replace("out: &mut BTreeMap<String, Vec<u8>>","out: &mut SiteTable")
    i=raw.index('                .replace(',raw.index("fn collect_files("))
    raw=raw[:i]+""";
            out.insert(&rel, &std::fs::read(&path).expect("read built asset"));
"""+raw[raw.index("        }",i):]
    raw=raw.replace('.get("404.html")\n        .map(Vec::as_slice)', '.get("404.html")')
    return raw
