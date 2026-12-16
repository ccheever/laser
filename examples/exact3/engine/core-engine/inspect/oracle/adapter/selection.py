from .runtime import section

def selection(src):
    src=section(src,'                match kind {','\n            ),\n            Event::Press', '''                *EventKind::ALL.get(k::ce_inspect_event(*kind as u32).unwrap() as usize)?,
''')
    src=section(src,'                        let h = row\n                            .handlers','                        Some(plan.str(plan.action', '''                        let handlers:Vec<_>=row.handlers.iter().map(|h|plan.handler(h)).collect();
                        let events:Vec<_>=handlers.iter().map(|h|h.event as u8).collect();
                        let at=usize::try_from(k::ce_inspect_handler(&events,kind as u8).unwrap()).ok()?;
                        let h=handlers[at];
''')
    src=section(src,'        Some(\n            self.plan\n                .slots','                    let val = session.slot', '''        let owners:Vec<_>=self.plan.slots.iter().map(|s|s.owner.is_some() as u8).collect();
        let mut rows=vec![0;owners.len()];
        let n=usize::try_from(k::ce_inspect_roots(&owners,&mut rows).unwrap()).unwrap();
        Some(
            rows[..n].iter().filter_map(|&i|{
                    let s=&self.plan.slots[i as usize];
''')
    src=src.replace('let (mut out,mut todo)=(BTreeSet::new(),vec!', 'let (mut out,mut todo)=(Vec::new(),vec!')
    src=src.replace('    out.into_iter().collect()\n\n}', '''    let mut text=Vec::new();
    let ends:Vec<_>=out.iter().map(|s|{
        text.extend_from_slice(s.as_bytes());
        u32::try_from(text.len()).unwrap()
    }).collect();
    let mut rows=vec![0;ends.len()];
    let n=usize::try_from(k::ce_inspect_paths(&text,&ends,&mut rows).unwrap()).unwrap();
    rows[..n].iter().map(|&i|std::mem::take(&mut out[i as usize])).collect()
}''')
    assert 'ce_inspect_paths' in src
    return src

def compile_app(src,replace):
    from .runtime import part
    src=replace(src,'with_refusal','        Self::inspect_compile(app,None,false,refuse)')
    src=replace(src,'with_session','        Self::inspect_compile(app,Some(session),false,|e|e.to_string())')
    src=replace(src,'verification_with_refusal','        Self::inspect_compile(app,None,true,refuse)')
    src=section(src,'    fn from_map(', '    /// The compiled plan.',part('compile'))
    src=section(src,'        if declaration == exact_core_plan::lists::VIEW', '        let tokens = self', '''
        let action=k::ce_inspect_site(declaration,exact_core_plan::lists::VIEW,!self.plan().component_uses.is_empty()).unwrap();
        if action==0 {return None}
        let use_id=use_id_for(session.core(),id);
        #[cfg(debug_assertions)]
        if action==2 {
            if let Some(dev)=self.inspect.dev.as_ref(){dev.visits.set(dev.visits.get()+1);}
        }
''')
    return section(src,'        for (write, pc) in writes.iter_mut().zip(pcs.iter())', '            if let Some(site) = dev.locations.table.get(1, key)', '''
        let present:Vec<_>=pcs.iter().map(|p|p.is_some() as u8).collect();
        let mut positions=vec![0;pcs.len()];
        let n=k::ce_inspect_writes(&present,writes.len().try_into().unwrap(),&mut positions).unwrap();
        for &at in &positions[..usize::try_from(n).unwrap()]{
            let write=&mut writes[at as usize];
            let key=pcs[at as usize].unwrap();
''')
