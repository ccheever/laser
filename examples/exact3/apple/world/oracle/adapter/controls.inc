fn aw_facts(f:ViewFacts)->k::GhView {
    k::GhView{x:f.points[0],y:f.points[1],scale:f.scale,top:f.safe[0],right:f.safe[1],bottom:f.safe[2],left:f.safe[3]}
}

fn aw_rust(v:k::GhView)->ViewFacts {
    ViewFacts{points:[v.x,v.y],scale:v.scale,safe:[v.top,v.right,v.bottom,v.left]}
}

impl WorldSession {
    fn aw_take(&self,cap:Option<usize>)->Option<String> {
        let mut slot=self.stashed_record.lock().unwrap_or_else(|e|e.into_inner());
        let fresh=self.handle().take_record();
        let size=fresh.as_ref().map_or(0,|s|s.text.len()) as u64;
        let ops=k::aw_inbox(&mut slot.0,fresh.is_some(),size,cap.is_some(),cap.unwrap_or_default() as u64).unwrap();
        if ops&1!=0 {slot.1=Some(fresh.unwrap().text);}
        if ops&2!=0 {slot.1.take()} else {None}
    }
}
