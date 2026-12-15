fn record_tag(record: &Record) -> u32 {
    match record {
        Record::Build=>0,Record::State(_)=>1,Record::StyleTrace{..}=>2,
        Record::Open(_)=>3,Record::Press(_)=>4,Record::Type{..}=>5,Record::Back=>6,
        Record::Scroll{..}=>7,Record::Clock{..}=>8,Record::Texts(_)=>9,
        Record::Url=>10,Record::Requests=>11,Record::Cancelled=>12,Record::Reply{..}=>13,
        Record::Inspect(_)=>14,Record::PublishedSite(_)=>15,Record::SelectNode(_)=>16,
        Record::Selected{..}=>17,Record::Mounted(_)=>18,Record::MountedAt{..}=>19,
        Record::SetToken{..}=>20,Record::SetStyle{..}=>21,Record::Style{..}=>22,
        Record::Revisions=>23,Record::ReplayDrafts=>24,Record::Relaunch=>25,Record::Close=>26
    }
}

fn send_journaled(&mut self, record: Record) -> JournalReceipt {
    let mut disposition=JournalDisposition::Keep;
    let result=match k::ios_dispatch(self.device.is_some(),record_tag(&record)).unwrap(){
        0=>Err(refused("iOS host is closed; launch a new host")),
        1=>self.why_build(),
        2=>self.relaunch().map_err(refused),
        3=>Err(refused("replay drafts are private to candidate validation")),
        4=>self.edit_token(record),
        5=>self.edit_style(record,None,|_,answer,_|Ok(answer)),
        6=>self.close().map_err(refused),
        7=>self.record_with_calls(record,&mut disposition),
        _=>unreachable!()
    };
    let code=match disposition {
        JournalDisposition::Keep=>0,JournalDisposition::Omit=>1,JournalDisposition::SecureType=>2
    };
    let disposition=match k::ios_receipt(code,result.is_err()).unwrap(){
        0=>JournalDisposition::Keep,1=>JournalDisposition::Omit,2=>JournalDisposition::SecureType,
        _=>unreachable!()
    };
    JournalReceipt{answer:Answer{at:self.at,result},disposition}
}

fn close(&mut self) -> Result<Answered,String> {
    self.stream=None;
    let mut request=0;
    let mut deleted=Ok(());
    let mut removed=Ok(());
    let mut device=self.device.take();
    loop {
        request=k::ios_close(request,device.is_some(),deleted.is_err(),
            device.as_ref().is_some_and(|d|d.is_closed()),removed.is_err()).unwrap();
        match request {
            0=>return Ok(Answered::Closed),
            1=>if let Some(carrier)=self.carrier.as_mut(){carrier.retire()},
            2=>deleted=checked(device.as_mut().unwrap().delete()),
            3=>{self.device=device;return Err(deleted.unwrap_err())},
            4=>removed=match fs::remove_file(&self.lease){
                Ok(())=>Ok(()), Err(e) if e.kind()==ErrorKind::NotFound=>Ok(()), Err(e)=>Err(e.to_string())
            },
            5=>{let _=fs::remove_file(&self.socket);},
            6=>return Err(deleted.unwrap_err()),
            7=>return Err(removed.unwrap_err()),
            8=>return Err("device already closed".into()),
            _=>unreachable!()
        }
    }
}

fn launch_at(app:&Path,dir:&Path)->Result<ResidentIos,String>{
    let parent=dir.parent();
    let name=parent.and_then(Path::file_name).and_then(|s|s.to_str());
    match k::ios_launch_at(parent.is_some(),name.is_some()).unwrap(){
        1=>Err("the iOS copy needs a session directory".into()),
        2=>Err("the session needs a name".into()),
        _=>Self::launch(name.unwrap(),app,dir).map(ResidentIos)
    }
}

fn listener_disconnected(kind:ErrorKind)->bool{
    k::ios_disconnected(match kind{
        ErrorKind::BrokenPipe=>1,ErrorKind::ConnectionReset=>2,ErrorKind::ConnectionAborted=>3,
        ErrorKind::NotConnected=>4,ErrorKind::UnexpectedEof=>5,_=>0
    }).unwrap()
}

fn exchange_line(stream:&mut Option<BufReader<UnixStream>>,wire:&Value)->Result<Vec<u8>,Box<Diagnostic>>{
    let mut line=Vec::new();
    let reply=stream.as_mut().map(|listener|
        writeln!(listener.get_mut(),"{wire}").and_then(|()|exact_session_host::read_reply(listener,&mut line)));
    match k::ios_line(reply.is_some(),reply.as_ref().is_some_and(Result::is_err),&line).unwrap(){
        0=>Ok(line),
        1=>Err(refused("iOS host is closed; launch a new host")),
        2=>{*stream=None;Err(refused(reply.unwrap().unwrap_err()))},
        3=>{*stream=None;Err(refused("the iOS listener closed before completing its reply"))},
        _=>unreachable!()
    }
}
