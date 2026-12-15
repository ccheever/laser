"""Small edits at host operation boundaries that retain the Rust signature."""
from pathlib import Path
import shutil

def patch(dst):
    shutil.copyfile('oracle/adapter/session.rs',dst/'session_k.rs')
    with (dst/'lib.rs').open('a') as lib: lib.write('mod session_k;\n')
    p=dst/'worker_modules.rs'
    s=p.read_text().replace("live: BTreeMap<u64, (CapabilityInfo, bool)>,",
        "state:[u32;2], live:Vec<u64>, tracking:Vec<u64>, stamps:Vec<Option<CapabilityInfo>>,")
    a=s.index('let live = &mut meta.appkit.modules.live;')
    b=s.index('        let capability = WorkerCapability',a)
    s=s[:a]+"""let p=&mut meta.appkit.modules;
            let (id,finish)=match answer {Answer::Sample(i)=>(i,false),Answer::Finish(i)=>(i,true)};
            let mut slot=[0];
            if !crate::k::ai_answer(&mut p.state,&mut p.live,id,finish,body.is_some(),&mut slot).unwrap(){
                return false
            }
            let stamp=&mut p.stamps[usize::try_from(slot[0]).unwrap()];
            if finish {stamp.take().unwrap()} else {stamp.as_ref().unwrap().clone()}
        };
"""+s[b:]
    p.write_text(s)
    p=dst/'worker_mac.rs'
    s=p.read_text()
    s=s.replace('BTreeMap<u32, (f64, f64)>','InputRows')
    a=s.index('#[derive(Default)]\nstruct IdentifierRows')
    b=s.index('impl Frame {',a)
    s=s[:a]+Path('oracle/adapter/names.rs').read_text()+s[b:]
    a=s.index('let since = previous')
    b=s.index('self.documents.insert(',a)
    s=s[:a]+'''let since=previous.and_then(|frame|frame.readers.documents.get(&node))
                    .map_or(self.revision,|doc| crate::k::ai_reader_since(
                        doc.generation==target.generation,doc.number==number,doc.source==source,
                        doc.since,self.revision).unwrap());
                '''+s[b:]
    a=s.index('self.recovery = if revision.header.whole')
    b=s.index('let mut names =',a)
    s=s[:a]+'''self.recovery=match crate::k::ai_recovery(0,(revision.header.whole!=0) as u32,0).unwrap(){
            0=>Recovery::Ready,1=>Recovery::Whole,_=>unreachable!()
        };
        '''+s[b:]
    p.write_text(s)
    p=dst/'worker.rs'
    s=p.read_text()
    s+=Path('oracle/adapter/tables.rs').read_text()
    for old,new in [
        ('cancelled_queue: VecDeque<Ticket>,','cancelled_queue: Vec<Ticket>, abort_cursor:[u32;1],'),
        ('cancelled_queue: VecDeque::new(),','cancelled_queue: Vec::new(), abort_cursor:[0],'),
        ('BTreeMap<u32, (f64, f64)>','InputRows'),
        ('BTreeMap<u32, f64>','InputRows'),
        ('BTreeMap<u32, (u32, u64)>','InputRows'),
        ('BTreeMap<Ticket, Exchange>','InputExchanges'),
        ('live_exchanges: BTreeMap::new()', 'live_exchanges: InputExchanges::default()'),
        ('BTreeMap::new()', 'InputRows::default()'),
        ('quiet.insert(node, iv);','quiet.put(node.into(),0,0,iv.0,iv.1);'),
        ('.quiet.get(&node)', '.quiet.interval(node)'),
        ('Some(&(lo, hi)) = interval', 'Some((lo, hi)) = interval'),
        ('.insert(target.node, (target.generation, _sequence));',
         '.put(target.node.into(),target.generation.into(),_sequence,0.,0.);'),
        ('.retain(|_, (_, sequence)| *sequence > published.revision_through);',
         '.acknowledge(published.revision_through);'),
    ]:
        assert old in s,old
        s=s.replace(old,new)
    # Keep the sorted K prefix between revisions. No host set reconstruction.
    assert s.count('BTreeSet<u32>')==2 and s.count('BTreeSet::new()')==1
    s=s.replace('BTreeSet<u32>','Vec<u32>').replace('BTreeSet::new()','Vec::new()')
    s=s.replace('BTreeMap, BTreeSet, VecDeque','BTreeMap, VecDeque')
    release='if !self.ctx.is_null() {'
    assert s.count(release)==1
    s=s.replace(release,'if crate::k::ai_token(true,!self.ctx.is_null()).unwrap()==2 {')
    start=s.index('unsafe fn start_styled')
    plain=s.index('pub unsafe extern "C" fn exact_worker_create_inputs',start)
    guard='if bytes.is_null() || len == 0 {'
    assert s[start:plain].count(guard)==1
    styled=s[start:plain].replace(guard,'if crate::k::ai_plan(!bytes.is_null(),len as u64,true).unwrap()!=0 {')
    s=s[:start]+styled+s[plain:]
    a=s.index(guard,s.index('pub unsafe extern "C" fn exact_worker_create_inputs'))
    b=s.index('    let plan_bytes',a)
    s=s[:a]+'''let status=crate::k::ai_plan(!bytes.is_null(),len as u64,measure.is_some()).unwrap();
    if status!=0 {
        let message=match status {
            1=>"empty plan; embed a compiled plan",
            2=>"missing text measurer; supply the platform callback",
            _=>unreachable!(),
        };
        return Box::into_raw(Box::new(WorkerSession::failed(message.into()))).cast()
    }
    let measure=measure.unwrap();
'''+s[b:]
    a=s.index('Notification::Verdict { verdict, .. } => match verdict')
    b=s.index('Notification::Opened',a)
    s=s[:a]+'''Notification::Verdict { verdict, .. } => {
                    if crate::k::ai_notification(verdict as u32,cfg!(any(exact_mac_calls,exact_mac_modules))).unwrap(){
                        self.error=crate::session_k::diagnostic(6,verdict);
                    }
                }
                '''+s[b:]
    s=s.replace('match worker.post_reserving_slot(event) {','''let result=worker.post_reserving_slot(event);
        let count=crate::k::ai_signal((identities.len()-1) as u64,result.is_ok()).unwrap();
        identities.truncate(usize::try_from(count).unwrap());
        match result {''').replace('identities.pop_back();','')
    for old,new in [
        ('scroll_observation(', 'crate::session_k::scroll('),
        ('f64::from(height).max(200.0)', 'crate::k::ai_height(f64::from(height)).unwrap()'),
        ('f64::from(viewport.height).max(200.0)', 'crate::k::ai_height(f64::from(viewport.height)).unwrap()'),
        ('(m.ready_cond && !m.closed).then_some', 'crate::k::ai_notify(m.ready_cond,m.closed).unwrap().then_some'),
        ('AxisOffer::MinContent => 0.,','AxisOffer::MinContent => f32::from_bits(crate::k::ai_measure(1,0).unwrap()),'),
        ('AxisOffer::Definite(w) => w,','AxisOffer::Definite(w) => f32::from_bits(crate::k::ai_measure(0,w.to_bits()).unwrap()),'),
        ('AxisOffer::MaxContent => f32::INFINITY,','AxisOffer::MaxContent => f32::from_bits(crate::k::ai_measure(2,0).unwrap()),'),
    ]:
        assert old in s,old
        s=s.replace(old,new)
    p.write_text(s)
    p=dst/'captured.rs'
    s=p.read_text().replace('exact_engine_api::scroll_observation(', 'crate::session_k::scroll(')
    a=s.index('    if bytes.is_null() || len == 0')
    b=s.index('    #[allow(unused_mut)]',a)
    s=s[:a]+'''    match crate::k::ai_plan(!bytes.is_null(),len as u64,measure.is_some()).unwrap() {
        1=>return Err("empty plan; embed a compiled plan".into()),
        2=>return Err("missing text measurer; supply the platform callback".into()),
        0=>{},
        _=>unreachable!()
    }
    let measure=measure.unwrap();
'''+s[b:]
    s=s.replace('if bytes.is_null() || len == 0 {','if crate::k::ai_plan(!bytes.is_null(), len as u64, true).unwrap()==1 {')
    a=s.index('        if current.construction.session != shown.construction.session')
    b=s.index('        let target = *target;',a)
    s=s[:a]+'''        let check=|bytes:&[u8],offset:u32| crate::k::ai_field(
            current.construction.session,shown.construction.session,current==shown,bytes,offset
        ).unwrap();
        match check(&[],0) {
            -1=>return Err("field completion WrongSession; use the issuing session".into()),
            -2=>return Err("field completion StaleGeneration; use the issuing construction".into()),
            _=>{}
        }
        let text=read(bytes,len)?;
        let value_count=match check(text.as_bytes(),offset) {
            -4=>return Err("field completion offset must separate the starting and settled UTF-8 values".into()),
            n=>u32::try_from(n).map_err(|_| "field value exceeds the observation arena; report a smaller editor value")?,
        };
'''+s[b:]
    p.write_text(s)
    for file in ['captured.rs','worker_carrier.rs']:
        p=dst/file
        s=p.read_text()
        a=s.index('let Some(source) = bytes')
        b=s.index('else {',a)
        s=s[:a]+'''let Some(source)=crate::session_k::source(bytes,r.source_offset,r.source_count) '''+s[b:]
        p.write_text(s)
