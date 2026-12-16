fn aw_facts(f:ViewFacts)->k::GhView {
    k::GhView{x:f.points[0],y:f.points[1],scale:f.scale,top:f.safe[0],right:f.safe[1],bottom:f.safe[2],left:f.safe[3]}
}

fn aw_rust(v:k::GhView)->ViewFacts {
    ViewFacts{points:[v.x,v.y],scale:v.scale,safe:[v.top,v.right,v.bottom,v.left]}
}

fn aw_stash_bytes(bytes: &mut Vec<u8>, size: u64, text: &str) {
    bytes.resize(size as usize, 0);
    let mut copied = 0;
    loop {
        let loan = k::aw_loan(size, copied).unwrap();
        if loan.n == 0 { break; }
        let start = loan.at as usize;
        let stop = start + loan.n as usize;
        let n = k::aw_stash(&text.as_bytes()[start..stop], &mut bytes[start..stop]).unwrap();
        assert_eq!(n, loan.n);
        copied += u64::from(n);
    }
}

impl WorldSession {
    fn aw_take(&self,cap:Option<usize>)->Option<String> {
        let mut slot=self.stashed_record.lock().unwrap_or_else(|e|e.into_inner());
        let fresh=self.handle().take_record();
        let size=fresh.as_ref().map_or(0,|s|s.text.len()) as u64;
        let (state, bytes) = &mut *slot;
        match k::aw_inbox(state, fresh.is_some(), size, cap.is_some(), cap.unwrap_or_default() as u64).unwrap() {
            0 => None,
            1 => {
                aw_stash_bytes(bytes, state.size, &fresh.unwrap().text);
                None
            }
            2 => Some(String::from_utf8(std::mem::take(bytes)).unwrap()),
            3 => { *bytes = Vec::new(); Some(fresh.unwrap().text) }
            _ => unreachable!(),
        }
    }
}

fn aw_name(name:&str)->bool {
    let mut bytes=name.as_bytes();
    loop {
        let n=k::aw_chunk(bytes.len() as u64).unwrap() as usize;
        let more=bytes.len()>n;
        let take=k::aw_utf8_part(&bytes[..n+usize::from(more)],more).unwrap() as usize;
        if k::aw_open(&bytes[..take]).unwrap() {return true;}
        if !more {return false;}
        bytes=&bytes[take..];
    }
}

fn aw_session_message(code:u32,size:u64)->String {
    let mut buf=[0;96];
    let n=k::aw_session_text(code,size,&mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}

fn aw_panicked(payload:Box<dyn std::any::Any+Send>)->String {
    let mut op=0;
    let mut value:Option<String>=None;
    loop {
        op=k::aw_panic(op,value.is_some()).unwrap();
        value=match op {
            0=>return aw_session_message(4,0)+&value.unwrap()+&aw_session_message(5,0),
            1=>payload.downcast_ref::<&str>().map(|s|(*s).to_owned()),
            2=>payload.downcast_ref::<String>().cloned(),
            3=>payload.downcast_ref::<exact_game_core::data::refusal::Fragment>().map(|f|format!("{f:?}")),
            4=>Some(aw_session_message(3,0)),
            _=>unreachable!(),
        };
    }
}
