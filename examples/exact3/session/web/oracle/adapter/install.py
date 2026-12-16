"""Apply narrow replacements to scratch only. Each anchor must be unique."""
from pathlib import Path
here=Path(__file__).resolve().parent

def install(src):
    def change(a,b):
        nonlocal src
        assert src.count(a)==1,a
        src=src.replace(a,b)
    def span(a,b,repl):
        start=src.index(a)
        end=src.index(b,start)
        change(src[start:end],repl)
    def body(name,repl):
        begin=src.index('{',src.index('fn '+name+'('))+1
        end=src.index('\n    }',begin)
        change(src[begin:end],'\n        '+repl)
    change('use exact_session::authored::{Shift, Sources};','mod sw_authored;\nuse sw_authored::{Shift, Sources};')
    change('mod build;', 'extern crate sw_abi as k;\nmod build;')
    span('fn helper_at(', '#[cfg(test)]\nmod lookup_tests;', (here/'lookup.rs').read_text())
    src+='\n'+(here/'carrier.rs').read_text()
    body('launch_at','''let id=dir.file_name().and_then(|s|s.to_str());
        match k::sw_launch_at(dir.parent().is_some(),id.is_some()).unwrap(){
            1=>Err("the web copy needs a parent directory".into()),
            2=>Err("the web copy needs a name".into()),
            _=>Self::launch(app,dir.parent().unwrap(),id.unwrap())
        }''')
    span('        if session_id.is_empty()', '            return Err("Use a nonempty', '''        if !k::sw_id(session_id.as_bytes()).unwrap() {
''')
    span('        let port = port\n', '            .ok_or(', '''        let port = port.filter(|p|k::sw_port(*p).unwrap())
''')
    change('exact_session_host::revision_of(current_design.as_bytes(), design.source().as_bytes())','sw_revision(&current_design, design.source())')
    body('refresh_revision','self.about.design=sw_revision(&self.current_design,self.design.source());')
    body('send_record','self.sw_send(record,disposition)')
    span('        if typing && answer.result.is_err()', '        JournalReceipt {','''        disposition=[JournalDisposition::Keep,JournalDisposition::SecureType,JournalDisposition::Omit][
            k::sw_journal(typing,answer.result.is_err(),disposition as u32).unwrap() as usize];
''')
    span('            if reply["recoverEdit"]', '                    self.recovery = Some(Recovery','''            let request=k::sw_read(reply["recoverEdit"]==true,reply["recoveryPending"]==true,self.recovery.is_some()).unwrap();
            if request!=1 {
                if request==2 {
''')
    span('        let name = if self\n            .recovered', '        let publication = PublicationDir', '''        let name=sw_slot(true,&self.recovered);
''')
    span('        let mut name = "reopen-a";', '        (name, PublicationDir', '''        let name=sw_slot(false,&self.replacement);
''')
    span('        if reply["editAcknowledged"]', '            Ok(())', '''        if k::sw_ack(accept,reply["editAcknowledged"]==true,reply["editDeferred"]==true,reply["editAbsent"]==true).unwrap(){
''')
    span('        let Err(decision) = self.acknowledge_edit', '        self.recovery = Some(Recovery', '''        let ack=self.acknowledge_edit(id,accept);
        match k::sw_settle(ack.is_ok(),self.replaying,baseline.is_some()).unwrap(){
            0=>return Ok(None),
            1=>{
                self.replacement=baseline;
                self.recovered=None;
                self.replace_port(port.unwrap());
                return Ok(None);
            }
            2=>return Err(ack.unwrap_err()),
            _=>()
        }
        let decision=ack.unwrap_err();
''')
    change('exact_session_host::BuildInput::changed(\n                &file,','build::changed(\n                &file,')
    change('exact_session_host::BuildInput::changed(&input_file,','build::changed(&input_file,')
    span('            self.next_offer = self','            Some(self.next_offer)', '''            let n=k::sw_next(self.next_offer).unwrap();
            if n==0{return Err("This session used every edit offer id. Start a new session.".into());}
            self.next_offer=n;
''')
    span('                *disposition = match (capture', '                    _ => {', '''                *disposition = match k::sw_capture(sw_flag(&capture["secure"]),sw_flag(&capture["accepted"])).unwrap(){
                    0=>JournalDisposition::Keep,1=>JournalDisposition::SecureType,2=>JournalDisposition::Omit,
''')
    change('            if reply["staleSelection"] == true {','''            let tag=k::sw_reply(reply["staleSelection"]==true,reply["inputRefusal"].is_string(),
                reply["missingInput"]==true,reply["error"].is_string(),sw_kind(record)==2,capture.is_some()).unwrap();
            if tag==1 {''')
    change('if let Some(message) = reply["inputRefusal"].as_str() {','if tag==2 || tag==3 { let message=reply["inputRefusal"].as_str().unwrap();')
    change('let id = if reply["missingInput"] == true {','let id = if tag==2 {')
    change('if matches!(record, Record::Type { .. }) && capture.is_none() {','if tag==5 {')
    span('                let id = offer_id\n', '                self.offer = Some(Offer {','''                let action=k::sw_offer(offer_id.unwrap_or(0),edit_id.unwrap_or(0),url.is_some(),publication.is_some(),
                    matches!(publication,Some((Prepared::Reopen{..},_,_)))).unwrap();
                let port=match action{
                    1=>return Err("The document did not return the session's offer id; reopen the page".into()),
                    2=>return Err("The edit offer did not report its URL; reopen the page".into()),
                    3=>return Err("accepted edit has no publication receipt; reopen the page".into()),
                    4=>Some(self.claim_port(candidate_port)?),
                    _=>None,
                };
                let id=offer_id.unwrap();
                let url=url.unwrap();
                let (prepared,key,input)=publication.unwrap();
''')
    span('            let sources = if found.source_revision', '            found.identity =','''            let sources=match k::sw_source(found.source_revision.as_bytes(),self.sources.revision().as_bytes(),self.launched_sources.revision().as_bytes()).unwrap(){
                1=>&self.sources,2=>&self.launched_sources,
                _=>return Err("the page supplied an unknown source revision; reopen it".into())
            };
''')
    span('            self.build.previous_key = Some', '            self.opened = false;', '''            build::relaunched(&mut self.build,&self.launch_key);
''')
    span('                    self.closed = true;', '                }\n                if self.offer.is_none()', '''                    if let Err(e)=self.sw_retire(false,true){
                        return self.refused(exact_diag::ids::CLI_INTERNAL,e)
                    }
''')
    span('        if !self.closed {\n            if self\n                .exchange(', '\n    }\n}\n\n#[cfg(test)]','''        let _=self.sw_retire(true,true);''')
    from .state import session,exchange
    from .wire import wire,receive,restart
    src=restart(receive(wire(exchange(session(src,here),here),here),here),here)
    change('reply["port"]\n            .as_u64()', 'sw_value(self.payload.port)')
    change('reply["offer"].as_u64()', 'sw_value(self.payload.offer)')
    change('reply["candidate_port"].as_u64()', 'sw_value(self.payload.candidate)')
    change('reply["offer_url"].as_str().map(str::to_owned)', 'sw_text(&self.text,self.payload.url).map(str::to_owned)')
    change('reply["inputRefusal"].as_str()', 'sw_text(&self.text,self.payload.refusal)')
    assert src.count('reply["error"].as_str()')==3
    src=src.replace('reply["error"].as_str()', 'sw_text(&self.text,self.payload.error)')
    change('serde_json::from_value(reply).map_err(|error| format!("Web answer:', 'sw_answer(self.payload,&reply).map_err(|error| format!("Web answer:')
    assert src.count('Result<serde_json::Value, String>')==2
    src=src.replace('Result<serde_json::Value, String>', 'Result<Vec<u8>, String>')
    change('let reply: serde_json::Value = sw_receive','let reply = sw_receive')
    # The original raw carrier probe inspects arbitrary JSON from Web::read.
    assert src.count('.read()')==7
    src=src.replace('.read()', '.read_line_bytes()')
    change('fn read(&mut self) -> Result<Vec<u8>, String> {','''#[cfg(test)]
    fn read(&mut self) -> Result<serde_json::Value, String> {
        sw_other(&self.read_line_bytes()?).map_err(|error| error.to_string())
    }
    fn read_line_bytes(&mut self) -> Result<Vec<u8>, String> {''')
    change('serde_json::from_value(reply["editReloaded"].clone())',
           'sw_other(&reply).and_then(|v|serde_json::from_value(v["editReloaded"].clone()))')
    change('Reopened = serde_json::from_value(reply)', 'Reopened = sw_other(&reply).and_then(serde_json::from_value)')
    change('format!("Web decision: {reply}")','format!("Web decision: {}",sw_display(&reply))')
    change('format!("Web edit decision: {reply}")','format!("Web edit decision: {}",sw_display(&reply))')
    change('format!("Web launch: {ready}; {e}")','format!("Web launch: {}; {e}",sw_display(&ready))')
    # Project the K record at the call site. The host retains no mirror.
    return src.replace('self.at,','self.live(),').replace('self.replaying','self.session.replay != 0')
