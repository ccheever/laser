"""Install only in a scratch copy. Rust tests never change."""
from pathlib import Path
import shutil

here=Path(__file__).resolve().parent

def edit(path, old, new):
    s=path.read_text()
    assert s.count(old)==1,old
    path.write_text(s.replace(old,new))

def bindings(tree,tmp):
    package=tree/'engine/core-engine'
    abi=package/'ce-bindings'
    abi.mkdir(exist_ok=True)
    (abi/'Cargo.toml').write_text("""[package]
name = "ce-bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    shutil.copy(tmp/'abi/data.rs',abi/'lib.rs')
    (abi/'build.rs').write_text("""fn main(){
    println!("cargo:rerun-if-changed={}/libdata.a",env!("CE_DATA_LIB"));
    println!("cargo:rustc-link-search=native={}",env!("CE_DATA_LIB"));
    println!("cargo:rustc-link-lib=static=data");
}
""")
    edit(package/'Cargo.toml','[dependencies]','[dependencies]\nce-bindings = { path = "ce-bindings" }')
    lock=tree/'Cargo.lock'
    text=lock.read_text()
    pos=text.index('dependencies = [',text.index('name = "exact-core-engine"'))+len('dependencies = [')
    lock.write_text(text[:pos]+'\n "ce-bindings",'+text[pos:]+'\n[[package]]\nname = "ce-bindings"\nversion = "0.1.0"\n')

def install(package):
    src=package/'src'
    edit(src/'lib.rs','module_samples: std::collections::BTreeMap<usize, (u64, u64)>','module_samples: Vec<u64>')
    shutil.copy(here/'subscriptions.rs',src/'data/subscriptions.rs')
    ibex=src/'ibex_carrier.rs'
    code=ibex.read_text().split('    let mut verdicts = Vec::new();')[0]
    code=code.replace('const MAX_CALL_ROUNDS: usize = 64;', '')
    code=code.replace('        IbexAppCarrier::from_plan((*self.plan).clone(), ibc_bytes, config)', '''        let mut req=[0;3];
        let op=ce_bindings::ce_open_ibex_carrier(&mut req,1,2,3).unwrap();
        assert_eq!((op,req),(10,[1,2,3]));
        IbexAppCarrier::from_plan((*self.plan).clone(), ibc_bytes, config)''')
    ibex.write_text(code+(here/'ibex.rs').read_text())
    data=src/'data.rs'
    code=data.read_text()
    a=code.index('    /// Deliver each committed clipboard')
    b=code.index('    fn session_deadline',a)
    end=code.index('    /// Window activation')
    code=code[:a]+(here/'messages.rs').read_text()+code[b:end]+(here/'facts.rs').read_text()+(here/'pool.rs').read_text()
    # Data-free delivery always has the same verdict, including replay.
    for disabled in ('ce_deliver_reply(false,false,0,0,0,false)',
                     'ce_deliver_reply_unlanded(false)',
                     'ce_deliver_reply(false,false,0,0,0,false)'):
        old='        Verdict::UnknownCapability\n    }'
        assert old in code
        code=code.replace(old,'        Verdict::ALL[ce_bindings::'+disabled+'.unwrap() as usize]\n    }',1)
    code=code.replace('        Verdict::Dropped\n    }','        Verdict::ALL[ce_bindings::ce_set_surface_record(false,false,0,0,0).unwrap() as usize]\n    }',1)
    data.write_text(code)
    state=src/'state.rs'
    edit(state,'surface_messages: Vec<SurfaceMessage>', 'surface_messages: crate::data::Messages')
    state.write_text(state.read_text().replace('surface_messages: Vec::new()', 'surface_messages: Default::default()'))
    edit(state,'conditional: alloc::collections::BTreeMap<Ticket, (usize, [u8; 32])>', 'conditional: crate::data::Conditional')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text().replace('conditional: alloc::collections::BTreeMap::new()', 'conditional: Default::default()'))
    code=data.read_text()
    def splice(a,b,new):
        nonlocal code
        i=code.index(a)
        j=code.index(b,i)
        code=code[:i]+new+code[j:]
    splice('    fn check_reply_admitted_data(', '    pub(super) fn deliver_reply(', (here/'admission.rs').read_text())
    splice('    pub(super) fn released_http(', '    fn land_reply(', (here/'http.rs').read_text())
    code=code.replace('if current_key != expected_key {','if !ce_bindings::ce_data_revalidate(resource? as u64,cond_res as u64,&current_key,&expected_key).unwrap() {')
    code=code.replace('if forbids_keep {','''let policy=ce_bindings::ce_data_keep_commit(http,value.is_some(),receipt.answer_committed,true,forbids_keep,resolved_from_304.is_some(),resolved_from_304.is_some_and(|(i,_)|i==res_idx)).unwrap();
                if policy==1 {''').replace('if cond_res == res_idx {','if policy==2 {')
    splice('            let extra = if self.calls.keep_finished', '            self.calls.settled.set', '''            self.calls.ticket_visits.set(ce_bindings::ce_data_call_visits(self.calls.ticket_visits.get() as u64,self.calls.settled.get() as u64,self.calls.keep_finished.get()).unwrap().try_into().unwrap());
''')
    splice('                return empty(match error {','            }\n            Err(error) => {','''                let suspended=matches!(error,ActionError::Core(CoreVerdict::Door(DoorVerdict::Suspended)));
                let door=matches!(error,ActionError::Core(CoreVerdict::Door(_)));
                return empty(Verdict::ALL[ce_bindings::ce_data_receipt(true,suspended,door,invalid).unwrap() as usize]);
''')
    splice('                return empty(if invalid {','            }\n        };','''                return empty(Verdict::ALL[ce_bindings::ce_data_receipt(false,false,false,invalid).unwrap() as usize]);
''')
    code=code.replace('        (verdict, writes)\n    }\n\n    pub fn set_window_focus', '        (Verdict::ALL[ce_bindings::ce_data_land(invalid,verdict as u32).unwrap() as usize], writes)\n    }\n\n    pub fn set_window_focus')
    data.write_text(code+(here/'kept.rs').read_text())
    code=data.read_text()
    code=code.replace('if const { SELECT & (exact_core_plan::TIMERS | exact_core_plan::CARRIED) != 0 } {','if ce_bindings::ce_issued_deadline(false, SELECT).unwrap() {')
    splice('        if by_ms.is_none() && self.timing.clock.is_some()', '        #[cfg(not(exact_core_no_std))]\n        let live_end', '''        let mut end=ce_bindings::ce_clock_due(first.at_ms,first.now_ms,by_ms.unwrap_or_default(),by_ms.is_some(),self.timing.clock.is_some()).unwrap();
        if end<0. {return None;}
''')
    code=code.replace('end = end.max(live);','end = ce_bindings::ce_data_seek(first.at_ms,end,live).unwrap();')
    code=code.replace('if first.at_ms > end {','if ce_bindings::ce_data_seek(first.at_ms,end,end).unwrap()<0. {')
    splice('        #[cfg(not(exact_core_no_std))]\n        if self.timing.arm.uncaptured_live','        let Some(sample) = self.timing.clock','''        let arm=&self.timing.arm;
        let due=self.session.as_ref().and_then(Session::due).unwrap().1;
        if !ce_bindings::ce_data_accept_live(arm.uncaptured_live,arm.selected,ce_due_tag(due),first.at_ms,arrival_ms).unwrap(){return;}
''')
    splice('        let now = if (first.now_ms', '\n    }\n\n    fn drive_due(', '''        self.drive_due(ce_bindings::ce_live_due(arrival_ms,sample,first.now_ms).unwrap());''')
    code=code.replace('let remaining = end - session.now();','let remaining=ce_bindings::ce_data_advance(end,session.now()).unwrap();')
    code=code.replace('let cutoff = live_start.map_or(end, |sample| end.min(sample));','let cutoff=ce_bindings::ce_clock_due_armed(end,live_start.unwrap_or_default(),live_start.is_some()).unwrap();')
    code=code.replace('let limit_total = live || armed.is_none();','let limit_total=ce_bindings::ce_data_limit_total(live,armed.is_some()).unwrap();')
    code=code.replace('let target_now = live_start.unwrap_or(at);','let target_now=ce_bindings::ce_data_firing(at,live_start.unwrap_or_default(),live_start.is_some()).unwrap();')
    for target in ['target_now','at','done','start_now','end_now','now']:
        code=code.replace(f'({target} - session.now()).max(0.)',f'ce_bindings::ce_data_advance({target},session.now()).unwrap()')
    code=code.replace('let mut result = Verdict::Accepted;\n        let mut timer_refused = false;', 'let mut batch=[0;4];')
    code=code.replace('timer_refused = true;', '')
    splice('                        if result == Verdict::Accepted {','                        (verdict, Vec::new())','')
    code=code.replace('                let (cause, arrival) = match armed {','''                assert_eq!(ce_bindings::ce_data_due_result(&mut batch,ce_due_tag(due),verdict as u32,any_routed,any_reset).unwrap(),0);
                let (cause, arrival) = match armed {''')
    splice('        self.apply_window_commit(any_routed, any_reset, due_opened);','\n    }\n\n    #[cfg(not(exact_core_no_std))]', '''        self.apply_window_commit(batch[2]!=0,batch[3]!=0,due_opened);
        let result=ce_bindings::ce_data_due_finish(&batch,completed).unwrap();
        (Verdict::ALL[(result&255) as usize],result&256!=0)''')
    splice('        if scheduled.map(|(at, _)| at) != step.scheduled_ms {', '        let advance_by =', '''        let check=ce_bindings::ce_data_replay_clock(live,firing.live.as_ref().map_or(0,|l|l.samples.len() as u32),scheduled.is_some(),step.scheduled_ms.is_some(),scheduled.map_or(0.,|s|s.0),cutoff,step.scheduled_ms.unwrap_or_default()).unwrap();
        if check!=0{return Verdict::ALL[check as usize];}
''')
    # Keep the borrowed transaction and journal projection. The visitor and
    # both post-visit lists live in the K frame for the whole batch.
    code=code.replace('        let mut live_fired: Vec<(usize, exact_core_plan::Due, f64)> = Vec::new();','')
    start=code.index('        let completed = self.session.as_mut().unwrap().visit_due_bounded(')
    visit=code.index('                let index = self.log.forgotten',start)
    transaction=code[visit:code.index('                if live && verdict == Verdict::Accepted',visit)]
    # Only the K batch accumulates these booleans. Each transaction
    # supplies the effects of its own firing, even following a refusal.
    code=code[:start].replace('let mut any_routed = false;', '').replace('let mut any_reset = false;', '')+code[start:]
    transaction=transaction.replace('let (verdict, writes) = match session.run_due_at', 'let (verdict, writes, routed, reset) = match session.run_due_at')
    transaction=transaction.replace('any_routed = true;', '').replace('any_reset |= did_reset;', '')
    transaction=transaction.replace('(Verdict::Accepted, writes)', '(Verdict::Accepted, writes, routed, did_reset)')
    transaction=transaction.replace('(verdict, Vec::new())', '(verdict, Vec::new(), false, false)')
    transaction=transaction.replace('any_routed,any_reset','routed,reset')
    assert 'any_routed' not in transaction and 'any_reset' not in transaction
    start=code.index('        let completed = self.session.as_mut().unwrap().visit_due_bounded(')
    end=code.rindex('        #[cfg(all(',start,code.index('        for (pos, index, handler_name, old_slots, write_pcs) in dev_turns',start))
    code=code[:start]+(here/'visits.rs').read_text().replace('// RUST_SESSION_TRANSACTION',transaction)+code[end:]
    data.write_text(code+'''
fn ce_due_value(tag:u64,id:u64)->exact_core_plan::Due{
    use exact_core_plan::Due::*;
    let i=id as usize;
    match tag {0=>Then(i),1=>Queue(i),2=>Timer(i),3=>Poll(i),4=>LiveTime,_=>unreachable!()}
}
fn ce_due_tag(d:exact_core_plan::Due)->u32{
    use exact_core_plan::Due::*;
    match d {Then(_)=>0,Queue(_)=>1,Timer(_)=>2,Poll(_)=>3,LiveTime=>4}
}
''')
    code=data.read_text()
    code=code.replace('        let answer = match (http, reply) {','''        let (tag,status,failure,ok)=match &reply{
            Reply::Response{status,..}=>(0,*status as u32,0,false),
            Reply::Failed{kind,..}=>(1,0,*kind as u32,false),
            Reply::Called(r)=>(2,0,0,r.is_ok()),
            Reply::Durable(_)=>(3,0,0,false),
            #[cfg(exact_canvas_draw)]
            Reply::Drawn(_)=>(4,0,0,false),
        };
        let op=ce_bindings::ce_deliver_reply(true,http,tag,status,failure,ok).unwrap();
        let answer = match (op, reply) {''')
    for old,new in [('(true, Reply::Response { status: 304, .. })','(51, _)'),
                     ('(true, Reply::Response { status, body, .. }) if (200..300).contains(&status)','(50, Reply::Response { body, .. })'),
                     ('(true, Reply::Response { status, .. })','(52, Reply::Response { status, .. })'),
                     ('(true, Reply::Failed { kind, message })','(53..=56, Reply::Failed { message,.. })'),
                     ('(false, Reply::Called(Err(error)))','(57, Reply::Called(Err(error)))'),
                     ('(false, Reply::Called(Ok(bytes)))','(58, Reply::Called(Ok(bytes)))'),
                     ('Some(Ok(value)) if value.conforms(&self.plan, ty)','Some(Ok(value)) if ce_bindings::ce_data_call_answer(true,true,value.conforms(&self.plan,ty)).unwrap()==0')]:
        assert old in code,old
        code=code.replace(old,new)
    splice('                let code = match kind {','                Err(WorkFailure::new(code,','''                let code=["offline","timeout","refused","error"][(op-53) as usize];
''')
    splice('            let landed = match target {','            if let Some((index, value))', '''            let family=match target{WorkTarget::Member{family,..}=>Some(family),_=>None};
            let paged=matches!(target,WorkTarget::Resource(i) if SELECT & exact_core_plan::PAGINATED!=0 && self.plan.pagination(exact_plan::ResourcesId(i as u32)).is_some());
            let landed=match ce_bindings::ce_data_call_write(http,receipt.answer_committed,family.is_some(),paged,resource.is_some()).unwrap(){
                2=>family.and_then(|i|session.member_call_write(i).map(|v|(i,v))),
                1=>resource.map(|i|(i,answer)),
                _=>None,
            };
''')
    code=code.replace('ROUTES && self.plan.router.is_some_and(|s| slots.contains(&s))','ce_bindings::ce_data_routed(ROUTES,self.plan.router.is_some(),self.plan.router.is_some_and(|s|slots.contains(&s))).unwrap()')
    code=code.replace('ROUTES && (self.plan.router).is_some_and(|slot| receipt.writes.contains(&slot))','ce_bindings::ce_data_routed(ROUTES,self.plan.router.is_some(),self.plan.router.is_some_and(|s|receipt.writes.contains(&s))).unwrap()')
    code=code.replace('        Calls::take_calls(self)','        if ce_bindings::ce_released_calls(true).unwrap(){Calls::take_calls(self)}else{Vec::new()}')
    code=code.replace('        self.session\n            .as_mut()\n            .map_or_else(exact_core_plan::WorkEvents::default, |s| s.work_events())','        if ce_bindings::ce_work_events(true,self.session.is_some()).unwrap(){self.session.as_mut().unwrap().work_events()}else{Default::default()}')
    data.write_text(code)

    code=data.read_text()
    start=code.index('        #[cfg(test)]\n        if verdict == Verdict::CommitRefused')
    seeds=code[start:code.index('        #[cfg(not(exact_core_no_std))]',start)]
    delivery=(here/'delivery.rs').read_text().replace('// ORIGINAL_TEST_SEEDS',seeds)
    splice('    pub(super) fn deliver_reply(', '    pub(super) fn released_http(',delivery)
    splice('    fn land_reply(', '    fn land_reply_mode(', '')
    data.write_text(code.replace('Some((cond_res, expected_key)) = resolved_from_304','Some((_cond_res, expected_key)) = resolved_from_304'))

    code=data.read_text()
    splice('#[derive(Clone, Debug)]\npub struct Capability', '/// What a delivery', (here/'capability.rs').read_text())
    splice('        Capability {\n            record,','\n    }', """        let mut words=[0;4];
        assert_eq!(ce_bindings::ce_capability_info(record.ticket(),info.session,info.generation,&mut words).unwrap(),0);
        Capability{record,words,stamp}""")
    splice('        Err(if cap.info.session', '\n    }', """        let v=ce_bindings::ce_data_path_check_reply_admitted(false,self.view.scene.session(),cap.info().session,false,false,false,0).unwrap();
        Err(Verdict::ALL[v as usize])""")
    splice('        let cancelled = self', '        if let Some(store)', """        if !ce_bindings::ce_data_path_cancelled_work(true,self.session.is_some()).unwrap(){return Vec::new()}
        let cancelled=self.session.as_mut().unwrap().take_cancelled();
""")
    code=code.replace('cap.info.session','cap.info().session').replace('cap.info.ticket','cap.ticket()')
    code=code.replace('exact_core_plan::kept::kept_declared(&self.plan,', 'declared(&self.plan,')
    code=code.replace('let forbids_keep = http && exact_core_plan::kept::forbids_keep(&resp_headers);',
                      'let (forbids_keep,_,new_etag,new_modified)=header_fields(&resp_headers);')
    code=code.replace('exact_core_plan::kept::extract_validators(&resp_headers)', '(new_etag,new_modified)')
    data.write_text(code)

def witness(package):
    # ABI output stays byte-for-byte unchanged in a separate module.
    import re
    abi=package/'ce-bindings'
    generated=abi/'lib.rs'
    code=generated.read_text()
    (abi/'archive.rs').write_text(code)
    body='mod archive;\nuse archive::{LaserError,CeSpan};\n'+(here/'witness.rs').read_text()
    for signature,name,args in re.findall(r'^(pub fn (c[ed]_\w+)\(([^)]*)\) -> Result<[^>]+>) \{',code,re.M):
        actual=','.join(x.split(':')[0].strip() for x in args.split(','))
        body+=f'''
{signature} {{
    if skip("{name}") {{ return Ok(Default::default()); }}
    let v=archive::{name}({actual})?;
    witnessed("{name}");
    Ok(v)
}}
'''
    generated.write_text(body)
