"""Overlay the remaining graph request decisions. Payloads stay with their providers."""
def graph(s, sub, span, fragment):
    s=sub(s,'after_alias: derive.is_some() && graph.slots.len() < clock && cells.contains(&(clock - 1)),',
          '''after_alias: ffi::cp_data_root_reads(if derive.is_some(){2}else{1},
           graph.slots.len() as u32, clock as u32, &cells.iter().map(|&i|i as u32).collect::<Vec<_>>()).unwrap()==3,''')
    s=sub(s,'let mut readers = BTreeSet::new();','let mut readers=Vec::new();')
    s=sub(s,'readers.insert(step.operand as usize);','readers.push(step.operand as u32);')
    s=sub(s,'readers.into_iter().collect()', '''let len=readers.len() as u32;
    let used=ffi::cp_data_writes(&mut readers,len).unwrap();
    readers.into_iter().take(used as usize).map(|i|i as usize).collect()''')
    s=span(s,'fn tail_flags','pub(super) fn boot_question',fragment('question'))
    s=span(s,'if let Question::Sample(value)', 'let data = state.data.as_ref().expect("selected resource");','''let flags=question.page_flags();
        let effects=ffi::cp_data_question(kind(&question),SELECT,true,flags.is_some(),false,false,false,false).unwrap();
        if effects&1!=0 {
            state.graph.slots[cell(plan,resource,ResourcePart::Value)].value=loan(&question).clone();
        }
        ''')
    s=sub(s,'if let Some(flags) = tail_flags::<SELECT>(&question) {','if effects&4!=0 { let flags=flags.unwrap();')
    s=span(s,'if matches!(\n            question,','state.settled_guard_resources.insert(resource);','if effects&2!=0 {\n            ')
    s=sub(s,'if let Some(flags) = tail_flags::<SELECT>(question) {','''let flags=question.page_flags();
    let lengths=if SELECT & crate::PAGINATED!=0 && question.list_changed() {question.page_lengths()} else {None};
    let effects=ffi::cp_data_question(kind(question),SELECT,false,flags.is_some(),
        matches!(question,Question::Ask{..}) && data.is_current(resource),state.kept_seed.is_some(),
        question.list_changed(),lengths.is_some()).unwrap();
    if effects&4!=0 { let flags=flags.unwrap();''')
    s=span(s,'if let Question::Sample(value)','candidate.stage(','''if effects&1!=0 {
        let value=loan(question);
        ''')
    s=sub(s,'if !data.is_current(resource) {','if effects&8!=0 {')
    s=sub(s,'if question.list_changed() {','if effects&48!=0 {')
    s=sub(s,'if const { SELECT & crate::PAGINATED != 0 } {\n            if let Some(lengths) = question.page_lengths() {','if effects&16!=0 {\n            if let Some(lengths) = lengths {')
    s=sub(s,'if data.failed_family(family) {','if !ffi::cp_session_data_book(1,SELECT,true,data.failed_family(family),false,false,true).unwrap() {')
    s=sub(s,'(!data.is_http(target)).then','ffi::cp_session_data_book(2,SELECT,true,false,true,data.is_http(target),true).unwrap().then')
    s=sub(s,'if SELECT & crate::PAGINATED == 0 {','if !ffi::cp_session_data_book(3,SELECT,true,false,true,false,true).unwrap() {')
    s=sub(s,'.filter(|_| index < self.plan.mutations.len())','.filter(|_|ffi::cp_session_data_book(4,SELECT,true,false,true,false,index<self.plan.mutations.len()).unwrap())')
    s=sub(s,'.is_some_and(|(data, target)| data.is_http(target))','.is_some_and(|(data, target)| ffi::cp_session_data_book(5,SELECT,true,false,true,data.is_http(target),true).unwrap())')
    s=span(s,'if !matches!(self.work_state(cap)', 'return Err(ActionError::MissingRouter);','''let module=self.plan.module_named(self.plan.str(row.source));
        if !ffi::cp_session_data_publish(true,matches!(self.work_state(cap), TicketState::Live),
            module.is_some_and(|m|m.live),value.conforms(&self.plan,row.ty),
            module.map_or("",|m|self.plan.str(m.package)).as_bytes()).unwrap() {
            ''')
    s=span(s,'if let Some(value) = state.data.as_ref().and_then(|d| d.aggregate(index, None))','\n    }','''let aggregate=state.data.as_ref().and_then(|d|d.aggregate(index,None));
        match ffi::cp_session_data_value(DATA,true,true,aggregate.is_some()).unwrap() {
            1=>aggregate,
            2=>Some(&state.graph.slots[cell(&self.plan,index,ResourcePart::Value)].value),
            _=>None,
        }''')
    s=span(s,'        use crate::WorkTarget;', '\n    }',fragment('issuer'))
    s=span(s,'        let mut basis = Vec::new();', '\n    }',fragment('basis'))
    return s

def carry(s, sub, span):
    s=span(s,'let (_, _, old_ty, val) =','\n}', '''for (s,old_args,ty,value) in &carry.settled_resources {
        let key=s==source;
        let extent=old_args.len()==args.len();
        let equal=key && extent && old_args.iter().zip(args.iter()).all(|(a,b)| equivalent(a,b));
        let compatible=equal && types_compatible(&carry.old_plan,*ty,new_plan,row.ty);
        match ffi::cp_data_match_resource(key,extent,equal,compatible,compatible && value.conforms(new_plan,row.ty)).unwrap() {
            0=>continue,
            1=>return Some(value),
            _=>return None,
        }
    }
    None''')
    for zero in ['0','Vec::new()']:
        s=sub(s,'if !DATA {\n            return '+zero+';', '''if !ffi::cp_session_data_terminal(DATA,self.state.as_ref().is_some(),
            self.state.as_ref().is_some_and(|s|s.data.is_some())).unwrap() {
            return '''+zero+';')
    return s
