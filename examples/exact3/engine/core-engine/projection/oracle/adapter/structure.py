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
    text=replace(text,'            let k = old.iter().zip(&new)', '        #[cfg(test)]\n        if self.defects.misnumbered',read('gaps')+read('schedule'))
    text=text.replace('|(_, r, part)|','|(r, part)|').replace('for (_, r, part) in events','for (r, part) in events')
    text=replace(text,'        for run in runs {', '        built.index_held();','''
        let mut pending=Vec::with_capacity(permutation.len());
        for run in runs {
            for (a,b,slots) in run.splices {
                pending.push(Some(Splice::new(a,b,run.depth,slots)));
            }
        }
        built.splices=permutation.into_iter().map(|i|pending[i as usize].take().unwrap()).collect();
''')
    text=text.replace('        built.removed.sort_unstable();','''
        let positions=built.removed.iter().map(|r|r.0 as u32).collect::<Vec<_>>();
        let mut retired=vec![0;positions.len()];
        assert!(ce_bindings::ce_projection_retire_order(&positions,&mut retired).unwrap());
        built.removed=retired.into_iter().map(|i|built.removed[i as usize]).collect();''')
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
    text=replace(text,'        let mut fresh = BTreeMap::new();\n        built.fresh_runs(', '        if self.back_guards && !built.entries.is_empty()',read('bind_built'))
    text=text.replace('entries: &Rows<Entry>,','entries: &routing::Entries,')
    text=text.replace('entries: entries.clone(),','entries: entries.projected(&[]),')
    return text
