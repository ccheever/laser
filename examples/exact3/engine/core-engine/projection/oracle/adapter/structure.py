from .install import body,replace,read

def adapt(text):
    text=body(text,'new',read('splice'))
    text=text.replace('held: Vec<(usize, usize, usize, usize)>','held: Vec<u32>')
    text=body(text,'index_held','''
        self.held=self.splices.iter().enumerate().flat_map(|(j,s)|s.held.iter()
            .flat_map(move |&(a,b,offset)|[a as u32,b as u32,j as u32,offset as u32])).collect();
        assert!(ce_bindings::ce_projection_index(&mut self.held).unwrap());''')
    text=body(text,'holder','''
        let loc=ce_bindings::ce_projection_holder(&self.held,i.try_into().unwrap()).unwrap();
        (loc!=0).then(||((loc>>32) as usize-1,loc as u32 as usize))''')
    text=body(text,'ordered_items',read('order'))
    text=replace(text,'        let mut runs = Vec::with_capacity(self.splices.len());',
                 '        let mut placed = placed.into_iter()',read('apply_runs'))
    text=replace(text,'            let k = old.iter().zip(&new)', '            let (gone, came)', '''
            let trim=ce_bindings::ce_projection_structure(old,&new).unwrap();
            let (k,m)=(trim as u32 as usize,(trim>>32) as usize);
''')
    text=replace(text,'        let unordered = |w:', '        type Event =', '''
        let ranges=spans.iter().flat_map(|&(a,core::cmp::Reverse(d),b)|[a as u32,d as u32,b as u32]).collect::<Vec<_>>();
        let changed=runs.iter().map(|r|r.ix as u32).collect::<Vec<_>>();
        if !ce_bindings::ce_projection_spans(&ranges,&changed).unwrap(){return Ok(None);}
''')
    text=replace(text,'                    if !updates.iter().any(', '                    cur = reader.get(pid)', '''
                    if let Some(prow)=reader.get(pid) {extras.push(prow);}
''')
    text=text.replace('        updates.extend(extras);','''
        let key=|r:&TextNode| (u64::from(r.id.generation)<<32)|u64::from(r.id.slot);
        let ids=updates.iter().map(key).collect::<Vec<_>>();
        let ancestors=extras.iter().map(key).collect::<Vec<_>>();
        let mut slots=vec![0;extras.len()];
        let n=ce_bindings::ce_projection_ancestors(&ids,&ancestors,&mut slots).unwrap();
        updates.extend(slots[..n as usize].iter().map(|&i|extras[i as usize].clone()));''')
    text=text.replace('id == back_id.as_str()', 'id.with_str(|text|ce_bindings::ce_projection_guard(node,outlet,back_id.as_bytes(),text.as_bytes()).unwrap())')
    text=text.replace('if visit & exact_route::PLACEHOLDER_VISIT_BIT != 0 {\n            continue;', 'if !ce_bindings::ce_projection_guards(visit).unwrap() {\n            continue;')
    return text
