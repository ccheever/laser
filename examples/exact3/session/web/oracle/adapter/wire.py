def wire(src,here):
    def change(a,b):
        nonlocal src
        assert src.count(a)==1,a
        src=src.replace(a,b)
    def span(a,b,repl):
        start=src.index(a)
        change(src[start:src.index(b,start)],repl)
    change('fn recover_publication(&mut self) -> Result<serde_json::Value, String>', 'fn recover_publication(&mut self) -> Result<Vec<u8>, String>')
    change('serde_json::json!({"error":error})', 'sw_line(6,false,0,&error,"",None)')
    change('serde_json::json!({"recover_edit":publication.name()})', 'sw_line(5,false,0,publication.name(),"",None)')
    change('exact_session::api::send(&mut self.input, &command)', 'sw_write(&mut self.input, &command)')
    span('        let mut details = serde_json::json!', '        let exchange = |host:', '''        let command=sw_line(7,recovery.baseline,0,
            recovery.publication.as_ref().expect("published recovery").name(),
            self.launched_sources.revision(), recovery.url.as_deref());
''')
    change('exact_session::api::send(&mut host.input, &command)', 'sw_write(&mut host.input, &command)')
    change('message: serde_json::Value,','message: Vec<u8>,')
    assert src.count('exact_session::api::send(&mut self.input, &message)')==2
    src=src.replace('exact_session::api::send(&mut self.input, &message)','sw_write(&mut self.input, &message)')
    change('serde_json::json!({"edit_decision":{"id":id,"accept":accept}})','sw_line(2,accept,id,"","",None)')
    change('serde_json::json!({"finish_replay":false})','sw_line(4,false,0,"","",None)')
    span('        let position = if selection {','            .map_err(|error| format!("Request the web position:', '''        sw_write(&mut self.input,&sw_line(1,selection,0,"","",None))
''')
    return src+'\n'+(here/'wire.rs').read_text()

def receive(src,here):
    def change(a,b):
        nonlocal src
        assert src.count(a)==1,a
        src=src.replace(a,b)
    change('    pipe_failed: bool,','    pipe_failed: bool,\n    fields: [u32;15],\n    text: Vec<u8>,\n    payload: k::SwPayload,')
    change('exact_session::api::receive(&mut self.output)','sw_receive(&mut self.output,&mut self.fields,&mut self.text,&mut self.payload)')
    change('reply["recoverEdit"]==true,reply["recoveryPending"]==true','self.fields[1]!=0,self.fields[2]!=0')
    change('reply["editAcknowledged"]==true,reply["editDeferred"]==true,reply["editAbsent"]==true','self.fields[3]!=0,self.fields[4]!=0,self.fields[5]!=0')
    change('if reply[expected] == true {','if self.fields[expected]!=0 {')
    change('        expected: &str,','        expected: usize,')
    change('"replayReady"','6')
    assert src.count('"replaySettled"')==2
    src=src.replace('"replaySettled"','7')
    change('let capture = reply.get("typeCapture");\n            if let Some(capture) = capture {','let capture=self.fields[12]!=0;\n            if capture {')
    change('sw_flag(&capture["secure"]),sw_flag(&capture["accepted"])','self.fields[13],self.fields[14]')
    change('reply["staleSelection"]==true,reply["inputRefusal"].is_string(),\n                reply["missingInput"]==true,reply["error"].is_string(),sw_kind(record)==2,capture.is_some()','self.fields[8]!=0,self.fields[10]!=0,\n                self.fields[9]!=0,self.fields[11]!=0,sw_kind(record)==2,capture')
    change('            if let Some(error) = reply["error"].as_str() {\n                return Err(error.into());','            if tag==4 {\n                return Err(reply["error"].as_str().unwrap().into());')
    return src+'\n'+(here/'receive.rs').read_text()

def restart(src,here):
    def span(a,b,repl):
        nonlocal src
        start=src.index(a)
        src=src[:start]+repl+src[src.index(b,start):]
    span('        let name = self\n            .dir\n','\n    }\n\n    fn claim_port','        self.sw_restart_driver()')
    span('        let Some(recovery) = &self.recovery else {','            let publication = self.accepted_publication()?;', '''        let op=k::sw_resume(self.recovery.is_some(),self.recovery.as_ref().is_some_and(|r|r.publication.is_some())).unwrap();
        if op==0{return Ok(None);}
        if op==1{
''')
    span('        let resource = format!("port:{port}");','        let recovery = self.recovery.take()', '''        let resource=sw_resource(port);
        let live=self.leases.last().map_or("",|p|p.resource());
        let pending=self.recovery.as_mut().unwrap();
        let held=pending.port.as_ref().map_or("",|p|p.resource());
        match k::sw_listener(resource.as_bytes(),live.as_bytes(),held.as_bytes()).unwrap(){
            0=>(),
            1=>{let lease=pending.port.take().unwrap();self.replace_port(lease);}
            2=>{drop(pending.port.take());let lease=self.claim_port(Some(port))?;self.replace_port(lease);}
            _=>unreachable!(),
        }
''')
    assert src.count('&format!("port:{port}")')==1
    return src.replace('&format!("port:{port}")','&sw_resource(port)')+'\n'+(here/'restart.rs').read_text()
