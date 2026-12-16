from observe import src,replace
from pathlib import Path

def span(module, first, last, replacement):
    p=src/(module+'.rs')
    s=p.read_text()
    a=s.index(first)
    b=s.index(last,a+len(first))
    p.write_text(s[:a]+replacement+s[b:])

def door():
    span('lib','#[derive(Clone, Copy)]\nstruct Issued','struct Pending',Path('oracle/adapter/door.rs').read_text()+'\n')
    replace('lib','next: FIRST_TICKET,\n                issued: BTreeMap::new(),','book: Default::default(), log: Vec::new(),')
    span('lib','        let read = self\n            .door','        let answer = self.answer', '        let read=k::eo_read(self.door.page(capability.ticket),capability.ticket).unwrap();\n')
    span('lib','        let ticket = self.door.next;', '        CollectionCapability {','''        let ticket=self.door.reserve(kind as u32+1,op,read);
        let (info, stamp) = self.door.epoch.issue_for_owner(self.session, ticket, OWNER);
''')
    span('lib','        let Some(&Issued {','        let answered_op','')
    span('lib','        if kind != capability.kind','        if matches!(kind, CollectionKind::Replace',Path('oracle/adapter/answer.rs').read_text())
    replace('served','        let ticket = self.door.next;','')
    replace('served','        self.door.next += 1;','        let ticket=self.door.reserve(0,None,0);')

def source(body):
    # Compute the field offsets once and lend the same K record to Served.
    span('lib','        let first = plan.type_(declaration.shape).fields.start;', '        let sets = set_places(','''        let range=plan.type_(declaration.shape).fields;
        let projection=opened.projected_order();
        let slots=k::eo_slots(range.start,range.len,declaration.key.0,
            declaration.served.as_ref().and_then(|s|s.second_key).map_or(u32::MAX,|id|id.0),
            projection.map_or(u32::MAX,|(id,_)|id.0)).unwrap();
        let key_index=slots.primary as usize;
        let projected=projection.zip(links.projected)
            .map(|((_,descending),links)|(slots.projected as usize,descending,links.runner));
''')
    span('lib','        let collection = collection_id(', '        let served = match declaration.authority','''        let parts=catalog::Parts::new(opened,&origin.app_id)?;
        let collection=parts.id;
''')
    replace('lib','                let parts = catalog::Parts::new(opened, &origin.app_id)?;', '')
    replace('lib','served::Served::new(opened, &parts, shape, links)','served::Served::new(opened, &parts, shape, links,slots)')
    replace('served','    key: usize,\n    second_key: Option<usize>,','    slots: k::EoSlots,')
    replace('served','        parts: &catalog::Parts,\n        shape: u32,\n        links: CollectionLinks,',
            '        parts: &catalog::Parts,\n        shape: u32,\n        links: CollectionLinks,\n        slots: k::EoSlots,')
    span('served','        let start = inner.type_(declaration.shape).fields.start;', '        let field_pointers =', '')
    replace('served','            key,\n            second_key,','            slots,')
    span('served','    asked: Option<(Ticket, Asked)>','    /// Rows a reply','    pub(super) flight: k::EoFlight,\n')
    span('served','    /// Replaces released and not yet answered:', '    pub(super) counts:', '')
    # The unmodified test-only convert_each_row injects its own cost here.
    replace('served','    pub(super) counts: ServedCounts,','    #[cfg(test)]\n    pub(super) counts: ServedCounts,')
    span('served','/// Where the one request stands.', '/// Seeded excess', '')
    span('served','            asked: None,','            counts: ServedCounts', '            flight: Default::default(),\n            rows: None,\n')
    replace('served','            counts: ServedCounts::default(),','            #[cfg(test)]\n            counts: ServedCounts::default(),')
    replace('served','return self.convert_each_row(&value);','''let seeded=self.convert_each_row(&value);
            let n=std::mem::take(&mut self.counts.converted);
            assert!(k::eo_account(&mut self.flight,0,0,0,n as u64,0).unwrap());
            return seeded;''')
    span('served','        self.asked = Some((ticket, Asked::Out));','        let line = format!', '''        k::eo_source(&mut self.flight,1,ticket,false).unwrap();
''')
    body('served','pub fn close_served(','''        if let Some(s)=self.served.as_mut() {
            k::eo_source(&mut s.flight,3,0,s.paging.is_some()).unwrap();
            s.work=None;
            if let Some(page)=s.paging.as_mut(){
                (page.links.close)(page);
                s.rows=None;
                s.request=None;
            }
        }''')
    body('served','pub fn unstored_replies(','''        self.served.as_ref().map_or(0,|s|k::eo_unstored_replies(&s.flight).unwrap() as usize)''')
    replace('served','served.out -= 1;', 'k::eo_source(&mut served.flight,9,0,false).unwrap();')
    replace('served','served.asked.is_some()', 'served.flight.status!=0')
    body('served','pub(crate) fn take_source_work(','''        let s=self.served.as_mut()?;
        if k::eo_source(&mut s.flight,2,0,false).unwrap()==0 {return None}
        s.work.take()''')
    body('served','pub(crate) fn take_served_cancelled(','''        let Some(s)=self.served.as_mut() else {return vec![]};
        match k::eo_source(&mut s.flight,4,0,false).unwrap(){0=>vec![],t=>vec![t]}''')
    replace('served','            served.out += batches.len();','')
    span('served','        match served.asked {','    }\n\n    /// The served request\'s reply', '''        let mut snapshot=served.flight;
        match k::eo_source(&mut snapshot,5,capability.ticket,false).unwrap(){
            0=>Ok(()),code=>Err(Door::verdict(code as u32)),
        }
''')
    replace('served','        self.counts.replaces += 1;\n        self.counts.replaced_rows += rows.len();','''        assert_eq!(k::eo_source(&mut self.flight,8,rows.len() as u64,false).unwrap(),1);
''')
    replace('served','n.unsigned_abs() > source::NUMBER_KEY_MAX','k::eo_inexact(*n).unwrap()')
    for mod in ['served','paged']:
        replace(mod,'(200..300).contains(&response.status)','k::eo_http_ok(response.status as u32).unwrap()')

    replace('served','            self.rows = Some(Vec::new());','''            k::eo_source(&mut self.flight,7,0,false).unwrap();
            self.rows = Some(Vec::new());''')

    body('served','pub(crate) fn deliver_served(',Path('oracle/adapter/response.rs').read_text())
    body('served','pub fn served_counts(','''        self.served.as_ref().map(|s| {
            let f=s.flight;
            ServedCounts {
                requests:f.requests as usize, bytes:f.bytes, numbers:f.numbers, reread:f.reread,
                #[cfg(debug_assertions)]
                kind_inspections:f.inspections as usize,
                converted:f.converted as usize, replaces:f.replaces as usize, replaced_rows:f.replaced_rows as usize,
            }
        })''')
    replace('served','self.counts.kind_inspections += counts.kind_inspections;', 'assert!(k::eo_account(&mut self.flight,0,0,0,0,counts.kind_inspections as u64).unwrap());')
    replace('served','self.counts.kind_inspections += 1;', 'assert!(k::eo_account(&mut self.flight,0,0,0,0,1).unwrap());')
    replace('served','self.counts.converted += list_len(&value);', 'assert!(k::eo_account(&mut self.flight,0,0,0,list_len(&value) as u64,0).unwrap());')
    replace('served','self.counts.replaces += rows.len();','self.flight.replaces+=rows.len() as u64;')
    replace('served','self.flight.replaces+=rows.len() as u64;\n            self.counts.replaced_rows += rows.len();','self.flight.replaces+=rows.len() as u64;\n            self.flight.replaced_rows+=rows.len() as u64;')
    replace('served','let is_key = slot.is_some_and(|slot| slot == self.key || Some(slot) == self.second_key);',
            'let is_key=k::eo_key_error(why.field.unwrap_or(0),self.slots).unwrap();')
    replace('served','let value = match self.decode_mapped {\n            Some(decode) => {','''let route=k::eo_decode(0,self.decode_mapped.is_some(),false,false,false,false).unwrap();
        let value = match route {
            1 => {
                let decode=self.decode_mapped.unwrap();''')
    replace('served','            None => {\n                let (value, why, counts)', '            _ => {\n                let (value, why, counts)')
    p=src/'served.rs'
    s=p.read_text()
    cost='self.counts.bytes += counts.bytes;\n                self.counts.numbers += counts.numbers;'
    assert s.count(cost)==2
    p.write_text(s.replace(cost,'assert!(k::eo_account(&mut self.flight,counts.bytes,counts.numbers,0,0,0).unwrap());'))
    span('served','        let Some(value) = value else {','        #[cfg(all(test, debug_assertions))]','''        let conversion=k::eo_decode(route,false,value.is_some(),false,false,self.convert_ranked.is_some()).unwrap();
        if conversion==3 {
            assert!(k::eo_account(&mut self.flight,0,0,response.body.len() as u64,0,0).unwrap());
            let fallback=ordinary(Outcome::Response(response));
            let action=k::eo_decode(3,false,false,field_failure.is_some(),fallback.code=="shape",false).unwrap();
            return Err(match action {
                4=>self.field_refusal(field_failure.unwrap(),""),
                5=>fallback,
                _=>unreachable!(),
            });
        }
        let value=value.unwrap();
''')
    span('served','        let rows = match self.convert_ranked {','        let rows = rows.map_err','''        let rows=match conversion {
            6=>(self.convert_ranked.unwrap())(&self.convert,decoded),
            7=>self.convert.convert_flat(decoded),
            _=>unreachable!(),
        };
''')
    replace('served','self.counts.converted += rows.len();','assert!(k::eo_account(&mut self.flight,0,0,0,rows.len() as u64,0).unwrap());')

def page():
    span('paged','    /// The load the last answer', '    /// The next page, staged', '    ledger: std::cell::Cell<k::EoPage>,\n')
    replace('paged','    closed: bool,','')
    replace('paged','    pub(crate) counts: PageCounts,','')
    span('paged','        let mut counts = PageCounts::default();','        let state = Box::new', '''        let mut ledger=k::EoPage::default();
        k::eo_page(&mut ledger,1,0,0,false).unwrap();
''')
    replace('paged','            answered: std::cell::Cell::new(None),','            ledger: std::cell::Cell::new(ledger),')
    replace('paged','            closed: false,\n            counts,','')
    replace('paged','        page.closed = true;','        page.event(2,0,0,false);')
    replace('paged','        self.counts\n    }','''        let s=self.ledger.get();
        PageCounts { requests:s.requests as usize, commits:s.commits as usize, answered:s.answered as usize, most_out:s.high as usize, out:s.outstanding as usize }
    }

    fn event(&self, event:u32, value:u64, number:u32, last:bool) -> u32 {
        let mut ledger=self.ledger.get();
        let result=k::eo_page(&mut ledger,event,value,number,last).unwrap();
        self.ledger.set(ledger);
        result
    }''')
    replace('paged','?.state().counts)','?.state().counts())')
    replace('paged','    page.counts.ended();\n    #[cfg(test)]','    page.event(3,0,0,false);\n    #[cfg(test)]')
    replace('paged','        page.seen.insert(next.token.clone());','        page.event(4,0,0,false);\n        page.seen.insert(next.token.clone());')
    span('paged','    let final_page = page.next.is_none();','    page.committing =','    let final_page=page.event(5,0,0,false)==2;\n')
    replace('paged','            page.counts.requests += 1;\n            page.counts.minted();','''            // Preserve the original out-of-order test fault in the private ledger.
            let mut s=page.ledger.get();
            s.number+=1; s.requests+=1; s.outstanding+=1; s.high=s.high.max(s.outstanding); s.staged=0;
            page.ledger.set(s);''')
    span('paged','    page.answered\n','    let (number, rows)', '''    let decision=match &result {
        Ok(ack)=>page.event(6,ack.load_id,ack.page,ack.final_page),
        Err(_)=>page.event(7,0,0,false),
    };
''')
    replace('paged','    let (number, rows) = page.committing', '    let (_number, rows) = page.committing')
    replace('paged','Ok(_) if page.closed =>','Ok(_) if decision==2 =>')
    span('paged','        Ok(ack)\n            if ack.page !=', '            return Err("the answer names', '        Ok(_) if decision==3 => {\n')
    replace('paged','Ok(ack) if ack.load_id != FIRST_LOAD && ack.final_page =>','Ok(ack) if decision==4 =>')
    replace('paged','Ok(ack) if ack.load_id != FIRST_LOAD =>','Ok(ack) if decision==5 =>')
    span('paged','    let committed = page.answered.take();','    page.current = url.clone();','''    let resume=page.event(8,0,0,false);
    page.committing=None;
    let next=page.next.take();
    if resume!=2 { return }
    let url=next.unwrap().url;
    let state=page.ledger.get();
    page.load_id=Some(state.load);
    page.page=state.number.try_into().expect("page number");
''')

    replace('paged','    page.counts.requests += 1;\n    page.counts.minted();','')

    span('paged','        if paging.body_cursor().is_none() {','        let mut ledger=', '''        let body=paging.body_cursor().is_some();
        let mut resolved=None;
        let mut attempted=false;
        loop {
            match k::eo_first(body,attempted,resolved.is_some()).unwrap() {
                0=>break,
                1=>{resolved=exact_core_fetch::normalized_request_url(&first.url);attempted=true;},
                2=>{seen.insert(resolved.unwrap());break;},
                3=>{seen.insert(first.url.clone());break;},
                _=>unreachable!(),
            }
        }
''')
    span('paged','    served.counts.bytes += counts.bytes;', '        Ok(decoded) => decoded,','''    assert!(k::eo_account(&mut served.flight,counts.bytes,counts.numbers,0,0,0).unwrap());
    let failure_tag=match &decoded {
        Ok(_)=>0,Err(PageFailure::Rows(_))=>1,Err(PageFailure::CursorShape(..))=>2,
        Err(PageFailure::Link(..))=>3,Err(PageFailure::CrossOriginNext(..))=>4,
        Err(PageFailure::InvalidRequestUrl)=>5,
    };
    let action=k::eo_page_result(failure_tag,matches!(&decoded,Err(PageFailure::Rows(Some(_)))),served.convert_ranked.is_some()).unwrap();
    let (value,next)=match (action,decoded) {
''')
    for tag,pattern in [(3,'Rows(Some(why))'),(4,'Rows(None)'),(5,'CursorShape(pointer, actual)'),(6,'Link(reason, fix)'),(7,'CrossOriginNext(first, target, fix)'),(8,'InvalidRequestUrl')]:
        token=f'Err(PageFailure::{pattern})'
        replace('paged',token+' =>',f'({tag},{token}) =>')
    replace('paged','        Ok(decoded) => decoded,','        (1|2,Ok(decoded)) => decoded,')
    replace('paged','    };\n    let (number, max)', '        _=>unreachable!(),\n    };\n    let (number, max)')
    replace('paged','served.counts.reread += response.body.len() as u64;', 'assert!(k::eo_account(&mut served.flight,0,0,response.body.len() as u64,0,0).unwrap());')
    replace('paged','served.counts.converted += rows.len();', 'assert!(k::eo_account(&mut served.flight,0,0,0,rows.len() as u64,0).unwrap());')
    span('paged','    let rows = match served.convert_ranked','    let rows = rows.map_err', '''    let rows=match action {
        1=>served.convert.convert_flat(decoded),
        2=>(served.convert_ranked.unwrap())(&served.convert,decoded),
        _=>unreachable!(),
    };
''')
    replace('paged','fn failure(served:', '''pub(super) fn recover(why:&OriginRefusal)->bool {
    let kind=match why {
        OriginRefusal::RecoveryRequired=>1,
        OriginRefusal::Store(records::origin::StoreWhy::OpenAsCurrentWriter)=>2,
        OriginRefusal::Store(records::origin::StoreWhy::ReopenStore)=>3,
        _=>0,
    };
    k::eo_recover(true,kind).unwrap()
}

fn failure(served:''')
    span('paged','        Err(PageRefused::Replace(ReplaceRefusal::Port(', 'OriginAnswer::Served(Err(port_refusal(RECOVERY, why)))',
        '        Err(PageRefused::Replace(ReplaceRefusal::Port(why))) if recover(&why) => ')
    span('lib','            CollectionReply::Replaced(Err(ReplaceRefusal::Port(', 'OriginAnswer::Served(Err(port_refusal(RECOVERY, why)))',
        '            CollectionReply::Replaced(Err(ReplaceRefusal::Port(why))) if paged::recover(&why) => ')

def callbacks(body):
    replace('hook','use exact_core_engine::ActionHook;', 'use super::k;\nuse exact_core_engine::ActionHook;')
    replace('hook','if let Some((_, val)) = self.overrides.iter().find(|(id, _)| *id == slot) {','''let ids:Vec<_>=self.overrides.iter().map(|(id,_)|id.0).collect();
        let index=k::eo_override(&ids,slot.0).unwrap();
        if let Some((_,val))=self.overrides.get(index as usize) {''')
    span('hook','pub(crate) type CaptureFn = fn(', 'pub(crate) fn capture<','pub(crate) type CaptureFn = bool;\n\n')
    replace('links','hook::capture::<true>', 'true')
    p=src/'links.rs'
    p.write_text(p.read_text().replace('hook::capture::<false>','false'))
    span('hook','use std::collections::{BTreeMap, BTreeSet};','use std::rc::Rc;', '''use std::collections::BTreeSet;
pub(crate) struct Arguments { rows:Vec<k::EoSite>, steps:Vec<Vec<Step>> }
''')
    p=src/'hook.rs'
    p.write_text(p.read_text().replace('BTreeMap<(u32, u32), Vec<Step>>','Arguments'))
    span('hook','                    let arg_steps =','                    let mut snap', '''                    let index=k::eo_executable(&args.rows,arg_code.offset,arg_code.len).unwrap();
                    if index>>63!=0 {return Err(Trap::Malformed{pc:index as u32 as usize})}
                    let arg_steps=&args.steps[index as usize-1];
''')
    span('hook','        let mut args = BTreeMap::new();','        Ok(Self {','''        let sites:Vec<_>=state.declaration().sites.iter().map(|site|
            k::EoRange{offset:site.argument.offset,size:site.argument.len}).collect();
        let mut rows=vec![k::EoSite::default();sites.len()];
        let n=k::eo_prepare(&sites,&mut rows).unwrap() as usize;
        let steps=rows[..n].iter().map(|row|exact_core_eval::lower(plan.code(
            exact_plan::Code{offset:row.code.offset,len:row.code.size}))).collect::<Result<Vec<_>,_>>()?;
        let args=Arguments{rows,steps};
''')
    body('hook','fn eval_marked(','''        let mut previous=0;
        let mut result=None;
        loop {
            previous=k::eo_capture(self.capture,previous,!matches!(result,Some(Err(_)))).unwrap();
            match previous {
                1=>result=Some(capture::<false>(&mut self.state,plan,action,steps,scope,slot_values,&self.args)),
                2=>result=Some(capture::<true>(&mut self.state,plan,action,steps,scope,slot_values,&self.args)),
                3=>writes.extend(result.take().unwrap().unwrap()),
                4=>return Err(result.take().unwrap().unwrap_err()),
                0=>return Ok(()),
                _=>unreachable!(),
            }
        }''')
    body('development','pub fn type_from_host(','''        let mut prev=0;
        let mut input=Some(text);
        let mut before=0;
        let mut result=None;
        loop {
            prev=k::eo_development(1,prev,u32::from(self.engine.posted_len()!=0),true).unwrap();
            match prev {
                1=>{let _=self.run();},
                2=>{before=self.engine.next_turn_index(); result=Some(self.engine.type_from_host(test_id,input.take().unwrap()));},
                3=>self.after_turns(before),
                4=>self.publish_owed(),
                5=>return result.unwrap(),
                _=>unreachable!(),
            }
        }''')
    body('development','pub fn deliver_recorded(','''        let mut phase=0;
        let mut result=None;
        let mut before=0;
        let mut notify=Some(admitted);
        let mut payload=Some(reply);
        loop {
            phase=k::eo_record(matches!(capability,Capability::Source(_)),phase,
                !matches!(result,Some(Err(_)))).unwrap();
            match phase {
                1=>result=self.admit(capability).err().map(Err),
                2=>before=self.engine.next_turn_index(),
                3=>{
                    let Capability::Engine(cap)=capability else {unreachable!()};
                    result=Some(self.engine.deliver_recorded(cap,payload.take().unwrap(),notify.take().unwrap()));
                }
                4=>{
                    let Capability::Source(cap)=capability else {unreachable!()};
                    result=self.admit_served(cap).err().map(Err);
                }
                5=>notify.take().unwrap()(payload.as_ref().unwrap()),
                6=>{
                    let Capability::Source(cap)=capability else {unreachable!()};
                    result=Some(Ok(self.deliver_served(cap,payload.take().unwrap())));
                }
                7=>self.after_turns(before),
                8=>self.publish_owed(),
                9=>return result.unwrap(),
                _=>unreachable!(),
            }
        }''')
    body('development','pub fn running_plan(','''        let mut source=None;
        let mut bytes=None;
        let mut plan=None;
        let mut error=None;
        let mut phase=0;
        loop {
            phase=k::eo_running(phase,error.is_none()).unwrap();
            match phase {
                1=>match CollectionPlan::decode_with_account(envelope,Admission::Open,CollectionPlan::decode_extended) {
                    Ok(p)=>source=Some(p),Err(e)=>error=Some(e.to_string()),
                },
                2=>bytes=Some(source.as_ref().unwrap().plan().encode()),
                3=>match Plan::decode(&bytes.take().unwrap()) {
                    Ok(p)=>plan=Some(p),Err(e)=>error=Some(e.to_string()),
                },
                4=>error=feed_window(plan.as_mut().unwrap(),source.as_ref().unwrap().declaration()).err(),
                5=>return Err(error.unwrap()),
                0=>return Ok(plan.unwrap()),
                _=>unreachable!(),
            }
        }''')
    for signature,invocation,op in [
            ('pub fn acknowledge_dialogs(', 'self.engine.acknowledge_dialogs(shown)',5),
            ('pub fn style_traced(', 'trace(&mut self.engine,node,property,table)',5),
            ('pub fn located(', 'self.engine.located(kind,id)',5),
            ('pub fn image_sizes(', 'self.engine.image_sizes(sizes)',4)]:
        # FnOnce is a scoped host operation. K controls both invocation
        # and completion, including publication when the effect failed.
        invoke=invocation.replace('(shown)','(shown.take().unwrap())')
        setup='let mut shown=Some(shown);' if 'shown' in invocation else ''
        accepted='matches!(result,Some(Verdict::Accepted))' if op==4 else 'true'
        body('development',signature,f'''        {setup}
        let mut phase=0;
        let mut result=None;
        loop {{
            phase=k::eo_development({op},phase,0,{accepted}).unwrap();
            match phase {{
                2=>result=Some({invoke}),
                6=>{{let _=self.run();}},
                4=>self.publish_owed(),
                5=>return result.unwrap(),
                _=>unreachable!(),
            }}
        }}''')

    for signature,effect in [
        ('pub fn engine(', '&self.engine'), ('pub fn take_haptics(', 'self.engine.take_haptics(emit.take().unwrap())'),
        ('pub fn set_presented_dialogs(', 'self.engine.set_presented_dialogs(open)'),
        ('pub fn native_decision(', 'self.engine.native_decision()')]:
        setup='let mut emit=Some(emit);' if 'haptics' in signature else ''
        body('development',signature,f'''        {setup}
        let mut phase=0;
        let mut result=None;
        loop {{
            phase=k::eo_development(6,phase,0,true).unwrap();
            match phase {{
                2=>result=Some({effect}),
                5=>return result.unwrap(),
                _=>unreachable!(),
            }}
        }}''')

def rows(body):
    body('lib','pub(crate) fn row_value(',Path('oracle/adapter/rows.rs').read_text())
    body('lib','fn measure(&self, request:',Path('oracle/adapter/measure.rs').read_text())
    span('lib','    let list = match plan','            let name = plan.types', '''    let mut bytes=[0;6];
    let list=TypesId(k::eo_window(&wire::elems(plan),declaration.shape.0,plan.slots.len().try_into().expect("slot count"),&mut bytes).unwrap());
    if list.0 as usize==plan.types.len() {
''')
    span('lib','            TypesId(plan.types.len() as u32 - 1)','    let region = declaration.region','    }\n')
    span('lib','    code.push(Opcode::LoadSlot','    plan.regions[region].subject = Code','    code.extend(bytes);\n')

def session(body):
    replace('paged','use std::collections::HashSet;',Path('oracle/adapter/cursors.rs').read_text())
    replace('paged','seen: HashSet<String>,','seen: Cursors,')
    replace('paged','let mut seen = HashSet::new();','let mut seen=Cursors::default();')
    replace('paged','page.seen = HashSet::from([page.first.url.clone()]);','page.seen=Cursors::default(); page.seen.insert(page.first.url.clone());')
    replace('lib','if scroll && matches!(verdict, Verdict::Accepted | Verdict::Queued) {','if k::eo_scroll(scroll,verdict==Verdict::Accepted,verdict==Verdict::Queued).unwrap() {')
    span('lib','            let start =\n                if start.is_finite()', '            self.engine.set_boot_clock(start);','            let start=k::eo_launch(start).unwrap();\n')
    replace('hook','impl OriginHook {','''impl OriginHook {
    pub(crate) fn debt(&mut self,action:u32,ticket:u64,due:bool)->bool {
        let mut pair=[self.owed_by,u64::from(self.due)];
        let result=k::eo_debt(&mut pair,action,ticket,due).unwrap();
        self.owed_by=pair[0]; self.due=pair[1]!=0;
        result
    }''')
    p=src/'lib.rs'
    s=p.read_text()
    assert s.count("hook.due |= due;")==2
    p.write_text(s.replace("hook.due |= due;","hook.debt(1,0,due);"))
    replace('lib','let due = std::mem::take(&mut hook.due);','let due=hook.debt(2,0,false);')
    replace('lib','hook.owed_by = ticket;\n            hook.due = false;','hook.debt(3,ticket,false);')
    body('lib','fn publish_owed_core(',Path('oracle/adapter/publish.rs').read_text())
