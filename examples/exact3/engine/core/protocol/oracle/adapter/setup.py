"""Use the typed K decisions in the unchanged caller and test graph. The
journal's log is K's (../../../shared/journal.lsrk): TxnJournal keeps K's
records and its stamp and marks as K's words, beside each writer's typed
preimage (journal_types.rs, journal_impl.rs). The paged preimage list, the
scratch's reset step and the outcome record's finish take K's answers."""
from pathlib import Path
here=Path(__file__).parent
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
s=p.read_text()
s=section(s,"#[derive(Default)]\npub struct TxnJournal {","/// A list that grows a page at a time",
          (here/"journal_types.rs").read_text())
s=section(s,"impl TxnJournal {\n    pub(crate) fn begin(","pub(crate) enum Write {",(here/"journal_impl.rs").read_text())
def swap(old,new):
    global s
    assert s.count(old)==1,old
    s=s.replace(old,new)
swap("""        let pages = self.pages();
        pages
            .last()
            .map_or(0, |last| (pages.len() - 1) * PAGE + last.len())
""","""        let pages = self.pages();
        let last = pages.last().map_or(0, Vec::len);
        core_k::core_paged_len(pages.len() as u64, last as u64, PAGE as u64).unwrap() as usize
""")
swap("        if pages.last().is_none_or(|last| last.len() == PAGE) {\n",
     "        let last = pages.last().map_or(0, Vec::len) as u64;\n"
     "        if core_k::core_paged_grows(pages.len() as u64, last, PAGE as u64).unwrap() {\n")
swap("        if pages.len() > 1 && pages.last().is_some_and(Vec::is_empty) {\n",
     "        let last = pages.last().map_or(0, Vec::len) as u64;\n"
     "        if core_k::core_paged_shrinks(pages.len() as u64, last).unwrap() {\n")
swap("""        pages.truncate(len.div_ceil(PAGE).max(1));
        let before = (pages.len().max(1) - 1) * PAGE;
        if let Some(last) = pages.last_mut() {
            last.truncate(len.saturating_sub(before));
        }
""","""        pages.truncate(core_k::core_paged_keep(len as u64, PAGE as u64).unwrap() as usize);
        let kept = pages.len() as u64;
        if let Some(last) = pages.last_mut() {
            let held = last.len() as u64;
            last.truncate(core_k::core_paged_last(len as u64, kept, PAGE as u64, held).unwrap() as usize);
        }
""")
swap("        pop_vec(&mut self.journal.records, w.records, &mut budget);\n",
     "        pop_vec(&mut self.journal.records, w.records, &mut budget);\n"
     "        self.journal.images.truncate(self.journal.records.len());\n")
swap("        self.journal.records.truncate(w.records);\n",
     "        self.journal.records.truncate(w.records);\n        self.journal.images.truncate(w.records);\n")
swap("        trim(&mut j.records);\n","        trim(&mut j.records);\n        trim(&mut j.images);\n")
swap("        let previous_scope = core::mem::replace(&mut self.journal.stamp.watermark, start);\n",
     "        let previous_scope = core_k::core_journal_scope(&mut self.journal.k, start as u32).unwrap() as usize;\n")
swap("""            while v.len() > target && *budget > 0 {
                v.pop();
                *budget -= 1;
            }
""","""            let left = core_k::core_scratch_left(v.len() as u64, target as u64, *budget as u64).unwrap() as usize;
            *budget -= v.len() - left;
            while v.len() > left {
                v.pop();
            }
""")
swap("""        while self.journal.layout_preimages.len() > w.layout_preimages && budget > 0 {
            self.journal.layout_preimages.pop();
            budget -= 1;
        }
""","""        let held = self.journal.layout_preimages.len();
        let left = core_k::core_scratch_left(held as u64, w.layout_preimages as u64, budget as u64).unwrap() as usize;
        budget -= held - left;
        for _ in left..held {
            self.journal.layout_preimages.pop();
        }
""")
start=s.index("        while self.splices.len() > w.splices && budget > 0 {\n")
end=s.index("        self.reset(w);\n        true\n",start)
s=s[:start]+"""        // K steps through the batches past the watermark's, newest first.
        loop {
            let edits = self.splices.last().map_or(0, |b| b.edits.len());
            let mut step = [0u64; 2];
            let action = core_k::core_scratch_splice(self.splices.len() as u64, w.splices as u64,
                edits as u64, budget as u64, &mut step).unwrap();
            if let Some(last) = self.splices.last_mut() {
                while last.edits.len() > step[0] as usize {
                    last.edits.pop();
                }
            }
            budget = step[1] as usize;
            match action {
                0 => break,
                1 => {
                    self.splices.pop();
                }
                _ => return false,
            }
        }
"""+s[end:]
swap("        self.journal.stamp.watermark = w.previous_scope;\n",
     "        core_k::core_journal_scope(&mut self.journal.k, w.previous_scope as u32).unwrap();\n")
swap("""        let record = self
            .records
            .get_mut(self.completed)
            .ok_or(CoreVerdict::ResourceExhausted)?;
""","""        if !core_k::core_protocol_finish(self.completed as u64, self.records.len() as u64).unwrap() {
            return Err(CoreVerdict::ResourceExhausted);
        }
        let record = &mut self.records[self.completed];
""")
s=section(s,"    let keep = RETAINED /","\n}", """    let keep=core_k::core_scratch_trim(core::mem::size_of::<T>() as u64,v.len() as u64,v.capacity() as u64).unwrap() as usize;
    if keep<v.capacity() { v.shrink_to(keep); }""")
p.write_text(s)
