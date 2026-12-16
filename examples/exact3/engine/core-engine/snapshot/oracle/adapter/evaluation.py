"""Replace only the snapshot's evaluation storage and Scope callbacks."""
def attach(text, splice, snippet):
    text = splice(text, 'pub(super) struct EvalState', '    fn request(&self,query:',
                  snippet('evaluation') + '\n')
    text = text.replace('Some(self.state.now_ms)', 'self.state.k.borrow_mut().time_ms(0).ok()')
    text = splice(text, '        if let Some(reads) = &mut self.tracked_reads',
                  '        if let Some(v) = self.frame_slot_val',
                  '        self.track(Opcode::LoadSlot as u32,slot.0,pc)?;\n')
    text = text.replace('self.state\n            .slots\n            .get(slot.0 as usize)',
                        'self.state.slot(slot.0 as usize)')
    text = splice(text, '        if let Some(reads) = &mut self.tracked_reads',
                  '    fn resource(&mut self', snippet('derive'))
    text = splice(text, '    fn resource(&mut self', '    fn executable(',
                  snippet('resource_scope') + '\n' + snippet('mutation_scope') + '\n')
    text = text.replace('self.eval.slots.get(', 'self.eval.slot(')
    text = splice(text, '        if let Some(Some(v)) = self.eval.cached_derives',
                  '        let body = self.plan.derives', '''        let h=self.eval.k.borrow_mut().cached(0,idx as u32).unwrap();
        if h!=0 {return Some(self.eval.roots.borrow()[h as usize-1].clone());}
''')
    text = text.replace('self.eval.resources.get(idx).and_then(|v| v.as_ref())',
                        'self.eval.resource(idx as u32,9).1')
    text = splice(text, '        self.eval\n            .resource_is_placeholder',
                  '\n    }', '        self.eval.resource(idx as u32,10).1==Some(&Value::Bool(true))')
    text = splice(text, '        let tail = authored', '        // Initialize owned', '''
        let authored_arc = Arc::new(authored);
        let index = Rc::new(PlanIndex::new(Arc::clone(&authored_arc)));
        let mut eval = EvalState::new(Rc::clone(&index),routes,session.now())?;
        for (i,v) in slots.into_iter().enumerate() {eval.set_slot(i,v)?;}
        for (i,v) in resources.into_iter().enumerate() {
            eval.add_resource(v,resource_is_placeholder[i],pending_resources[i],
                              current_resources[i],failed_resources[i].take())?;
        }
        for (pending,failure) in pending_mutations.into_iter().zip(mutation_failures) {
            eval.add_mutation(pending,failure)?;
        }
        for row in &authored_arc.resource_pages {
            let name=authored_arc.str(authored_arc.resource(row.resource).name);
            if let Some(flags)=session.resource_tail(name) {eval.tail(row.resource.0,flags)?;}
        }
''')
    text = splice(text, '    let pending_resources = resource_is_placeholder.clone();',
                  '    if let (Some(router_slot)', '''    let mut eval=EvalState::new(Rc::clone(index),routes,0.0)?;
    for i in 0..plan.slots.len() {eval.set_slot(i,Value::Unit)?;}
    for (v,p) in resources.into_iter().zip(resource_is_placeholder) {
        eval.add_resource(v,p,p,!p,None)?;
    }
    for _ in &plan.mutations {eval.add_mutation(false,Value::NONE)?;}
''')
    return text.replace('eval.slots[router_slot.0 as usize] = initial;',
                        'eval.set_slot(router_slot.0 as usize,initial)?;').replace(
                            'eval.slots[i] = val;', 'eval.set_slot(i,val)?;')
