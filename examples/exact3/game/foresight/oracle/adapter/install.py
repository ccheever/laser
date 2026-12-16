dependent='chronobounce'
p=src/'hitstop.rs'
text=p.read_text()
p.write_text(text[:text.index('/// Active')]+Path('oracle/adapter/hitstop.rs').read_text()+text[text.index('#[cfg(test)]'):])
p=src/'moment.rs'
text=p.read_text()
# Inline tests construct malformed PNG fixtures with these private helpers.
helpers=text[text.index('fn crc32'):text.index('fn adler32')]+text[text.index('fn append_chunk'):text.index('fn encode_envelope')]
p.write_text(text[:text.index('fn crc32')]+Path('oracle/adapter/moment.rs').read_text()+'\n#[cfg(test)]\n'+helpers.replace('fn append_chunk','#[cfg(test)]\nfn append_chunk')+text[text.index('#[cfg(test)]'):])
p=src/'carry.rs'
t=p.read_text()
t=t.replace('entries: Vec<(Tick, Checkpoint)>,','''entries: Vec<Checkpoint>,
    ring: port_ffi::FsRing,
    ticks: Vec<u64>,''').replace('capacity: capacity.max(1),','''capacity: port_ffi::fs_window_capacity(capacity as u64).unwrap() as usize,
            ring: Default::default(), ticks: Vec::new(),''')
t=body(t,'pub fn capture(','''let tick=sim.tick();
let ckpt=sim.checkpoint();
self.ticks.resize((self.entries.len()+1).min(self.capacity),0);
self.ring=port_ffi::fs_ring_write(&mut self.ticks,self.ring.head,self.ring.count,self.capacity as u64,tick.0).unwrap();
let slot=self.ring.slot as usize;
if slot==self.entries.len() {self.entries.push(ckpt);}
else {self.entries[slot]=ckpt;}''')
t=body(t,'pub fn at_or_before(','''let r=port_ffi::fs_ring_find(&self.ticks,self.ring.head,target_tick.0).unwrap();
self.entries.get(r.slot as usize).map(|c|(Tick(self.ticks[r.slot as usize]),c))''')
p.write_text(t)
p=src/'lib.rs'
t=body(p.read_text(),'fn default() -> Self','''let b=port_ffi::fs_budget_default().unwrap();
Self{branches:b.branches,horizon_ticks:b.horizon,fork_bytes:b.bytes,max_trace_samples:usize::try_from(b.samples).expect("sample limit exceeds host range"),max_pages_copied:b.pages}''')
t=t.replace('let branch_cap = candidates.len().min(budget.branches as usize);','''let plan=port_ffi::fs_plan(candidates.len() as u64,budget.branches,budget.horizon_ticks,1).unwrap();
let branch_cap=plan.branches as usize;''',1)
t=t.replace('let branch_cap = candidates.len().min(budget.branches as usize);','''let plan=port_ffi::fs_plan(candidates.len() as u64,budget.branches,budget.horizon_ticks,threads as u64).unwrap();
let branch_cap=plan.branches as usize;''')
t=t.replace('candidates.len() > branch_cap','plan.truncated!=0').replace('u64::from(budget.horizon_ticks) + 1','plan.ticks').replace('threads.max(1).min(branch_cap)','plan.workers as usize')
t=t.replace('for branch_index in (worker_idx..branch_cap).step_by(worker_count) {','''for branch_index in std::iter::successors(Some(worker_idx), |&i| {
                        let slot=port_ffi::fs_next_job(i as u32,plan.workers,plan.branches).unwrap();
                        (slot!=u32::MAX).then_some(slot as usize)
                    }) {''')
a=t.index('let sample_cap =')
b=t.index('let mut child',a)
t=t[:a]+'''let quota=port_ffi::fs_quota(budget.max_trace_samples as u64,budget.max_pages_copied,plan.branches,branch_index.try_into().expect("branch index exceeds K range")).unwrap();
let (sample_cap,page_cap)=(quota.samples,quota.pages);
'''+t[b:]
t=t.replace('total_samples >= budget.max_trace_samples || pages_copied >= budget.max_pages_copied','!port_ffi::fs_admit(total_samples as u64,pages_copied,before_pages,child.pages_copied(),budget.max_trace_samples as u64,budget.max_pages_copied,false,false).unwrap()')
t=t.replace('pages_copied.saturating_add(copied_now) > budget.max_pages_copied','!port_ffi::fs_admit(total_samples as u64,pages_copied,0,copied_now,budget.max_trace_samples as u64,budget.max_pages_copied,false,true).unwrap()')
t=t.replace('samples.len() >= sample_cap || copied_before >= page_cap','!port_ffi::fs_admit(samples.len() as u64,0,0,copied_before,sample_cap,page_cap,true,false).unwrap()')
t=t.replace('copied_now > page_cap','!port_ffi::fs_admit(samples.len() as u64,0,0,copied_now,sample_cap,page_cap,true,true).unwrap()')
t=t.replace('pages_copied.saturating_add(child.pages_copied().saturating_sub(before_pages))','port_ffi::fs_charge(pages_copied,before_pages,child.pages_copied()).unwrap()')
t=t.replace('child.pages_copied().saturating_sub(before_pages)','port_ffi::fs_charge(0,before_pages,child.pages_copied()).unwrap()')
t=t.replace('pages_copied.saturating_add(pages)','port_ffi::fs_charge(pages_copied,0,pages).unwrap()')
t=t.replace('let mut sorted = schedule.clone();','let sorted=schedule;').replace('let mut sorted = recorded_inputs.to_vec();','let sorted=recorded_inputs;')
t=t.replace('sorted.sort_by_key(|b| b.offset_tick);','''let offsets:Vec<_>=sorted.iter().map(|b|b.offset_tick).collect();
let mut order=vec![0u32;offsets.len()];
assert!(port_ffi::fs_schedule(&offsets,&mut order).unwrap());''')
t=t.replace('while idx < sorted.len() && sorted[idx].offset_tick <= step {','''let limit=port_ffi::fs_due(&offsets,&order,idx.try_into().expect("input index exceeds K range"),step).unwrap() as usize;
while idx<limit {''').replace('sorted[idx].event','sorted[order[idx] as usize].event')
t=t.replace('first_divergent_tick.is_none() && orig.hash() != tuned.hash()','first_divergent_tick.is_none() && port_ffi::fs_diverges(false,orig.hash(),tuned.hash()).unwrap()')
t=body(t,'pub fn butterfly_divergence',Path('oracle/adapter/divergence.rs').read_text())
p.write_text(t)
p=src/'carry.rs'
t=body(p.read_text(),'pub fn pack<','''let r=port_ffi::fs_carry_start(0,schema_tag,0,&[]).unwrap();
assert_eq!(r.request,1);
let bytes=encode(value);
assert_eq!(port_ffi::fs_carry_complete(r.request,true).unwrap(),5);
Self{schema_tag,bytes}''')
t=body(t,'pub fn unpack<','''let r=port_ffi::fs_carry_start(1,self.schema_tag,expected_tag,&[]).unwrap();
match r.request{
    6=>Err(carry_reason(6,expected_tag,self.schema_tag,"")),
    2=>{
        let value=decode(&self.bytes);
        match port_ffi::fs_carry_complete(r.request,value.is_ok()).unwrap(){
            5=>Ok(value.unwrap()),7=>Err(carry_reason(7,0,0,&value.err().unwrap().to_string())),_=>unreachable!()
        }
    }
    _=>unreachable!()
}''')
t=body(t,'pub fn len(','port_ffi::fs_window_len(&self.ticks).unwrap() as usize')
t=body(t,'pub fn is_empty(','port_ffi::fs_window_empty(&self.ticks).unwrap()')
t=body(t,'pub fn land_with_carry(','''let r=port_ffi::fs_ring_find(&self.ticks,self.ring.head,target_tick.0).unwrap();
match r.request{
    8=>Err(carry_reason(8,target_tick.0,0,"")),
    3=>{
        let tick=Tick(self.ticks[r.slot as usize]);
        let checkpoint=&self.entries[r.slot as usize];
        let mut sim=checkpoint.open();
        let next=port_ffi::fs_carry_complete(r.request,true).unwrap();
        assert_eq!(next,4);
        let sent=sim.send(topic,carry);
        match port_ffi::fs_carry_complete(next,sent.is_ok()).unwrap(){
            5=>Ok((tick,sim)),9=>Err(carry_reason(9,0,0,&sent.err().unwrap().to_string())),_=>unreachable!()
        }
    }
    _=>unreachable!()
}''')
t+='''
fn carry_reason(code:u32, expected:u64, found:u64, detail:&str)->String {
    let mut out=vec![0;96+detail.len()];
    let n=port_ffi::fs_reason(code,expected,found,detail.as_bytes(),&mut out).unwrap() as usize;
    assert!(n<=out.len());
    out.truncate(n);
    String::from_utf8(out).unwrap()
}
'''
p.write_text(t)
# One driver for both forms. K controls event order, cuts and missing samples.
p=src/'lib.rs'
t=p.read_text()
for parallel in [False,True]:
    start=t.index('let mut idx = 0usize;')
    stop=t.index('let branch_pages =' if parallel else 'pages_copied =\n',start)
    args=['0','0','sample_cap','page_cap','1'] if parallel else ['total_samples as u64','pages_copied','budget.max_trace_samples as u64','budget.max_pages_copied','0']
    driver=Path('oracle/adapter/branch.rs').read_text()
    for k,v in zip(['INITIAL','PRIOR','SAMPLES','PAGES','PAR'],args):
        driver=driver.replace(k,v)
    if not parallel:driver+='total_samples=usize::try_from(state[3]).expect("sample count exceeds host range");any_truncated|=branch_truncated;\n'
    t=t[:start]+driver+t[stop:]
a=t.index('    pairs.sort_by_key(')
b=t.index('    Ok(PrecognitionReport',a)
t=t[:a]+'''    let rows:Vec<_>=pairs.iter().map(|(trace,pages)|port_ffi::FsBranch {
        index:trace.branch_index.try_into().unwrap(), truncated:trace.truncated as u32,
        samples:trace.samples.len() as u64, pages:*pages
    }).collect();
    let mut order=vec![0;rows.len()];
    let report=port_ffi::fs_collect(&rows,any_truncated,&mut order).unwrap();
    assert_eq!(report.ok,1);
    let mut slots:Vec<_>=pairs.into_iter().map(|(trace,_)|Some(trace)).collect();
    let branches=order.into_iter().map(|i|slots[i as usize].take().unwrap()).collect();
    let total_samples=usize::try_from(report.samples).unwrap();
    let pages_copied=report.pages;
    let truncated=report.truncated!=0;
'''+t[b:]
p.write_text(t)
