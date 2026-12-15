"""Use the typed K decisions in the unchanged caller and test graph."""
from pathlib import Path
src=Path("workspace/engine/core/src")
def section(s,start,end,body):
    assert s.count(start)==1,start
    i=s.index(start)
    j=s.index(end,i)
    return s[:i]+body+s[j:]
p=src/"journal.rs"
s=section(p.read_text(),"        let n = n.min(self.completed);","        self.records.drain", """        let keep=keep.unwrap_or(usize::MAX);
        let forgotten=core_k::core_protocol_forget(self.completed as u64,n as u64,keep as u64).unwrap() as usize;
        if keep<forgotten { self.records.swap(keep,forgotten); }
""")
s=section(s,"        let revision = self\n            .revision","        self.records.push(TurnRecord", """        let mut clocks=[0u64;3];
        let error=core_k::core_protocol_reserve(self.revision.0,self.stamp.0,self.records.len() as u64,
            limits.clock_ceiling,limits.outcome_records as u64,limits.query_writes,&mut clocks).unwrap();
        if error!=0 {return Err(exhausted);}
        self.records.try_reserve(1).map_err(|_| exhausted)?;
        self.reserved_end=Revision(clocks[0]);
        self.revision=Revision(clocks[1]);
        self.stamp=DedupStamp(clocks[2]);
""")
s=section(s,"        previous\n            .0","    }\n    pub(crate) fn issue_query_revision","""        if core_k::core_protocol_next(previous.0,self.reserved_end.0).unwrap() {
            Ok(Revision(previous.0+1))
        } else { Err(CoreFault::ResourceExhausted) }
""")
p.write_text(s)
p=src/"door.rs"
s=section(p.read_text(),"        match scope {\n            ScopeId::UiGeneration(g) if","    pub fn issue(","""        let (durable,root,_)=scope_words(scope);
        if !core_k::core_door_scope(self.session_id,self.ui_generation,durable,root).unwrap(){
            return Err(DoorVerdict::InvalidIdentity);
        }
        Ok(if durable {OwnerKind::Durable} else {OwnerKind::Ui})
    }
""")
s+="""
fn scope_words(s:ScopeId)->(bool,u64,u64) {
    match s{
        ScopeId::UiGeneration(g)=>(false,g,0),
        ScopeId::Durable{session_lineage,op_id}=>(true,session_lineage,op_id),
    }
}
"""
s=section(s,"        let live = self\n            .tickets","        Ok(live)","""        let ticket=self.tickets.get(cap.ticket_slot).ok_or(DoorVerdict::InvalidIdentity)?;
        let live=ticket.live.ok_or(DoorVerdict::InvalidIdentity)?;
        let (a,b,c)=scope_words(cap.scope_id);
        let (x,y,z)=scope_words(live.scope_id);
        if !core_k::core_door_identity(cap.session_id,live.session_id,cap.ticket_slot,live.ticket_slot,
            cap.ticket_gen,live.ticket_gen,ticket.generation,cap.class as u32,live.class as u32,
            cap.owner_kind==OwnerKind::Durable,live.owner_kind==OwnerKind::Durable,a).unwrap() ||
            !core_k::core_door_same_scope(a,b,c,x,y,z).unwrap() {
            return Err(DoorVerdict::InvalidIdentity);
        }
        self.owner(cap.scope_id)?;
""")
s=section(s,"        if reply.class != live.class", "    pub(crate) fn finish(","""        match core_k::core_door_reply(live.class as u32,reply.class as u32,
            live.expected_seq.is_some(),cap.expected_seq.is_some(),reply.seq.is_some(),
            live.expected_seq.unwrap_or_default(),cap.expected_seq.unwrap_or_default(),reply.seq.unwrap_or_default()).unwrap(){
            0=>Ok(()),4=>Err(DoorVerdict::WrongClass),5=>Err(DoorVerdict::WrongSequence),_=>unreachable!()
        }
    }
""")
s=section(s,"        if cause.is_none() {","        self.close(cap);","""        let seq=cap.expected_seq.unwrap_or_default();
        if core_k::core_door_advance(cause.is_some(),cap.expected_seq.is_some(),seq).unwrap(){
            ticket.live=Some(CapabilityRecord{expected_seq:Some(seq+1),..cap});
            return Ok(());
        }
""")
p.write_text(s)
p=src/"journal.rs"
s=section(p.read_text(),"        if start > len {","            let undo = self.records.pop()", """        let work=core_k::core_journal_work(len as u64,start as u64,limit as u64).unwrap();
        if work==u64::MAX { return Err(CoreFault::OutOfBounds); }
        let mut replayed=0usize;
        while replayed < work as usize {
""")
s=section(s,"    let keep = RETAINED /","\n}", """    let keep=core_k::core_scratch_trim(core::mem::size_of::<T>() as u64,v.len() as u64,v.capacity() as u64).unwrap() as usize;
    if keep<v.capacity() { v.shrink_to(keep); }""")
s=s.replace("(*mark != stamp).then_some(mark)", "core_k::core_journal_first(stamp.turn.0,stamp.watermark as u64,mark.turn.0,mark.watermark as u64).unwrap().then_some(mark)")
p.write_text(s)
