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
