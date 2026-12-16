"""Replace bodies in a fresh copy. Each edit requires its original context."""
from pathlib import Path
from adapter.extend import graph, carry
from tree import tree, src, crate, write, rust

def sub(s, before, after):
    assert s.count(before)==1, before
    return s.replace(before,after)

def span(s, left, right, replacement):
    a=s.index(left)
    b=s.index(right,a+len(left))
    return s[:a]+replacement+s[b:]

def fragment(name):
    return Path('oracle/adapter',name+'.rs').read_text()

def data(s):
    s=span(s,'pub(super) fn sources','pub(super) fn mutation_cell',fragment('data'))
    s=sub(s,'start + index * 2 + usize::from(failed)',
          'ffi::cp_data_mutation_cell(start.try_into().unwrap(),index.try_into().unwrap(),failed).unwrap() as usize')
    s=span(s,'let offset = readers.binary_search','\n    }','''let ids:Vec<_> = readers.iter().map(|&i|i as u32).collect();
        let at=ffi::cp_data_failure_cell(self.mutation_start as u32,index.try_into().ok()?,&ids).unwrap();
        (at!=u32::MAX).then_some(at as usize)''')
    s=sub(s,'let data = state.data.as_ref().ok_or(Trap::Malformed { pc: 0 })?;', '''let link = ffi::cp_data_ask(state.data.is_some(),u32::from(state.run.is_some())).unwrap();
    if link as u32 == 8 { return Err(Trap::Malformed { pc: 0 }); }
    let data=state.data.as_ref().unwrap();''')
    s=sub(s,'state.run.ok_or(Trap::Malformed { pc: 0 })?,','state.run.unwrap(),')
    s=sub(s,'let current = answer.is_ok() || state.data.as_ref().is_some_and(|d| d.is_current(resource));',
          'let effects=ffi::cp_data_stage_reply(answer.is_ok(),state.data.as_ref().is_some_and(|d| d.is_current(resource))).unwrap();')
    s=sub(s,'false,\n        answer.is_err(),\n        current,','effects&1!=0, effects&2!=0, effects&4!=0,')
    s=sub(s,'if let Ok(value) = answer {','if effects&8!=0 { let value=answer.unwrap();')
    s=sub(s,'if SELECT & crate::SCHEDULED != 0 && self.state.as_ref().is_some_and(|s| s.schedule) {',
          'if ffi::cp_session_data_delivery(SELECT,self.state.as_ref().is_some_and(|s| s.schedule),false).unwrap() {')
    s=span(s,'if self.core.outcomes().len() == before','let Ok(writes) = self.settle(','''let requested=ffi::cp_session_data_receipt(false,
                    self.core.outcomes().len()!=before,matches!(self.work_state(cap),TicketState::Consumed),false,false).unwrap();
                if requested==0 { return Err(error); }
                ''')
    s=span(s,'[data, timer, live_time]','\n    }','''[data,timer,live_time].into_iter().flatten().reduce(|a,b| {
            let (i,j)=due_tag(a.1);
            let (k,l)=due_tag(b.1);
            if ffi::cp_session_data_due(b.0.to_bits(),k,l,a.0.to_bits(),i,j).unwrap() { b } else { a }
        })''')
    s=span(s,'while let Some((at, due)) = self.due().filter','if !visit(self, at, due)', '''while let Some((at,due))=self.due() {
            fires=ffi::cp_session_data_visit(at.to_bits(),through.to_bits(),last_at.unwrap_or(at.to_bits()),limit_total,fires).unwrap();
            if fires==0 { break; }
            if fires==4097 { exhausted=true; break; }
            last_at=Some(at.to_bits());
            ''')
    s=sub(s,'let mut fires = 0usize;', 'let mut fires = 0u32;')
    s=sub(s,'crate::Due::Queue(i) | crate::Due::Then(i) if DATA => {',
          'crate::Due::Queue(i) | crate::Due::Then(i) if ffi::cp_session_data_defer(DATA,due_tag(due).0).unwrap() => {')
    s=sub(s,'match due {\n            crate::Due::LiveTime => self.tick_live_times(),',
          '''let (kind,index)=due_tag(due);
        let index=index as usize;
        match ffi::cp_session_data_run_due(DATA,SELECT,kind,self.state.as_ref().is_some_and(|s|s.schedule)).unwrap() {
            1 => self.tick_live_times(),''')
    s=sub(s,'crate::Due::Timer(index) if const { SELECT & crate::TIMERS != 0 } => {','2 => {')
    s=sub(s,'crate::Due::Poll(index) if DATA => {','3 => {')
    s=span(s,'due if DATA','scheduled::step(self, at, due)','4 => { ')
    return graph(s,sub,span,fragment)

def delivered(s):
    s=span(s,'pub fn delivered_regions','/// A region a product',fragment('regions'))
    s=span(s,'match (DATA, SELECT & DELIVERED)','\n}', 'ffi::cp_data_mutations(DATA,SELECT,p.mutations.len() as u32).unwrap() as usize')
    s=sub(s,'p.code(row.subject) == subject && p.code(row.key) == key',
          'ffi::cp_data_delivered_interval(true,p.code(row.subject),p.code(row.key),subject,key).unwrap()')
    s=span(s,'        let Value::Record(landing) = source', '\n    }',fragment('landing'))
    s=span(s,'    if SELECT & DELIVERED != 0\n        && links.property_mask','        a.count(','''    let missing = !a.missing.is_empty();
    let check = |interval| ffi::cp_data_admitted(SELECT,links.property_mask,links.product.is_some(),
        !p.regions.is_empty(),missing,links.regions.is_some(),interval).unwrap();
    if check(false) && links.regions.is_some_and(|r|check((r.interval)(p).is_some())) {
''')
    s=sub(s,'if let Value::Record(_) = self.landing(plan) {',
          'if ffi::cp_session_data_rested(true,DELIVERED,matches!(self.landing(plan),Value::Record(_))).unwrap() {')
    s=span(s,'landing.resource == index as f64','\n        })','''ffi::cp_session_data_show(DELIVERED,true,true,true,true,landing.resource==index as f64,
                Items::ptr_eq(landing.held,held),Items::ptr_eq(landing.reply,answer)).unwrap()''')
    s=sub(s,'Some(l) if Items::ptr_eq(l.reply, l.held) =>','Some(l) if ffi::cp_data_stage_landing(true,Items::ptr_eq(l.reply,l.held)).unwrap()==1 =>')
    s=span(s,'let ask = match (target, held, state.landing','let held = ask.as_ref()', '''let code=ffi::cp_session_data_http_answer(SELECT,matches!(target,Target::Resource(_)),false,
            held.is_some(),matches!(held,Some(Value::List(_))),matches!(state.landing(&self.plan),Value::Bool(true)|Value::Record(_))).unwrap();
        let ask = if code==2 {
            let Target::Resource(index)=target else { unreachable!() };
            Some(Value::record(vec![held.unwrap().clone(),Value::Number(index as f64)]))
        } else { None };
        ''')
    return s

def terminal(s):
    s=sub(s,'use alloc::collections::BTreeSet;', 'use alloc::collections::BTreeMap;')
    s=span(s,'if row.owner.is_some()', '\n}', '''let mutations:Vec<_>=plan.mutations.iter().map(|m|m.slot.0).collect();
    let slot=|v:Option<SlotsId>| v.map_or(u32::MAX,|i|i.0);
    ffi::cp_session_data_snapshot(id.0,plan.slots.len() as u32,row.owner.is_some(),row.late,
        slot(plan.router),slot(plan.locale),slot(plan.format),&mutations).unwrap()''')
    s=span(s,'pub fn types_compatible','pub(super) fn match_carried_resource',fragment('terminal'))
    s=sub(s,'if !untouched {','if ffi::cp_session_data_extract(true,true,boot_inits.get(i).and_then(Option::as_ref).is_some(),untouched).unwrap() {')
    s=sub(s,'if !pending && !failed {','if ffi::cp_data_settled(true,pending,true,failed,true,true).unwrap() {')
    return carry(s,sub,span)

def guards(s):
    s=span(s,'fn guard_redirect_url','enum SingleVerdict',fragment('guards'))
    s=span(s,'/// Evaluate all guards on','fn route_index','')
    s=sub(s,'guards.iter().find_map(|g| g.hold_slot)','''let slots:Vec<_>=guards.iter().map(|g|g.hold_slot.map_or(u32::MAX,|s|s.0)).collect();
    let id=ffi::cp_data_hold_slot(&slots).unwrap();
    (id!=u32::MAX).then_some(SlotsId(id))''')
    s=span(s,'let mut out = BTreeSet::new();','\n}','''let mut ids:Vec<_>=guards.iter().flat_map(|g|g.resources.iter().map(|&i|i as u32)).collect();
    let n=ffi::cp_data_guard_resources(&mut ids).unwrap();
    ids[..n as usize].iter().map(|&i|i as usize).collect()''')
    s=span(s,'pub(super) fn check_all_tabs','fn tab_root_name',fragment('traversal'))
    s=span(s,'/// Evaluate route guards for active','/// Boot-time guard enforcement','')
    return span(s,'    match evaluate_active_and_tabs::<DATA>(', '\n}',fragment('boot'))

def prepare():
    dest=tree('adapted')
    for name,convert in [('data',data),('delivered',delivered),('terminal_reload',terminal),('guards',guards)]:
        path=src/'state'/(name+'.rs')
        write(dest/path,convert((rust/path).read_text())+'\nuse crate::cpdata::ffi;\n')
    write(dest/src/'state/scheduled.rs',fragment('scheduled'))
    write(dest/src/'lib.rs',(rust/src/'lib.rs').read_text()+'''
#[allow(dead_code,unused_imports)] mod cpjournal { include!(concat!(env!("CP_DATA_LIB"), "/../journal/journal.rs")); }
#[allow(dead_code,unused_imports)] mod cpdata { include!(concat!(env!("CP_DATA_LIB"), "/cpdata.rs")); }
''')
    write(dest/crate/'build.rs',sub((rust/crate/'build.rs').read_text(),'fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CP_DATA_LIB"));
    println!("cargo:rustc-link-lib=static=cpdata");
    println!("cargo:rustc-link-search=native={}/../journal",env!("CP_DATA_LIB"));
    println!("cargo:rustc-link-lib=static=journal");
    println!("cargo:rerun-if-changed={}/../journal/libjournal.a",env!("CP_DATA_LIB"));
    println!("cargo:rerun-if-changed={}/../journal/journal.rs",env!("CP_DATA_LIB"));
    println!("cargo:rerun-if-changed={}/libcpdata.a",env!("CP_DATA_LIB"));
    println!("cargo:rerun-if-changed={}/cpdata.rs",env!("CP_DATA_LIB"));'''))
    return dest
