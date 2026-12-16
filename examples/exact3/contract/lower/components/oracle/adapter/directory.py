from pathlib import Path
here=Path(__file__).resolve().parent

def install_directory(code,replace):
    code=replace(code,'    pub(crate) defs: BTreeMap','    pub(crate) active_component:',"    pub(crate) defs: Directory<'a>,\n")
    code=replace(code,"    /// Each lowered declaration's name tables", '\n}', '')
    code=code.replace('defs: BTreeMap<(String, ContextKey), ()>', 'defs: NamedDefs')
    code=code.replace('defs: &BTreeMap<(String, ContextKey), ()>', 'defs: &NamedDefs')
    code=code.replace('return Some(Prepared {','let defs=name_definitions(file,&called,defs); return Some(Prepared {')
    code=code.replace('let def_name = context.def_name(&c.name);','')
    code=replace(code,'        self.components.site_contexts =', '            let ct = &self.types.components[ci];','''
        self.components.defs.sites(site_contexts);
        let mut roots=vec![None;called_comps.len()];
        for ((name,context),(link,def_name)) in defs {
            if *link==u32::MAX {continue;}
            let ci=*link as usize;
            let c=&called_comps[ci];
''').replace('roots.entry(name).or_insert_with','roots[ci].get_or_insert_with')
    code=replace(code,'            self.components.defs.insert(', '                CompiledDef {','            self.components.defs.add(\n')
    code=code.replace('CompiledDef','BodyLoan').replace('for def in self.components.defs.values().cloned().collect::<Vec<_>>() {','''for i in 0..self.components.defs.rows.len(){
            let def=self.components.defs.get(i);''')
    code=code.replace('for ((cname, _), cdef) in &self.components.defs {','''for i in 0..self.components.defs.rows.len(){
                    let cdef=self.components.defs.get(i);
                    let cname=&cdef.component.name;''')
    code=code.replace('self.components.mappings.insert(def.id.0, tables);','self.components.defs.store(def.id.0,tables);')
    code=code.replace('Some((id, mut tables)) = def.and_then(|d| self.components.mappings.remove_entry(&d.0))','Some((id, index, mut tables)) = def.and_then(|d|self.components.defs.take(d.0))')
    code=code.replace('self.components.mappings.insert(id, tables);','self.components.defs.restore(id,index,tables);')
    code=replace(code,'        let context = self\n            .components\n            .site_contexts', '            return component_error(1', '        let Some(def)=self.components.defs.find(name,span) else {\n')
    code=replace(code,'                let mut writes: Vec<SlotsId>', '                let action_name =', '''
                let mut book=Occurrences::default();
                for state in &c.states{book.add(state.name.as_bytes());}
                for effect in a.effects().iter(){book.add(effect.target.as_bytes());}
                let mut writes:Vec<_>=book.link(c.states.len(),true).into_iter()
                    .filter_map(|id|id.checked_sub(1).map(|i|slots[i as usize])).collect();
                self.local_write(&a.body,&mut writes);
                let values:Vec<_>=writes.iter().map(|s|s.0).collect();
                let mut sorted=vec![0;values.len()];
                let n=cl_ffi::ffi::cl_components_writes(&values,&mut sorted).unwrap();
                let writes:Vec<_>=sorted[..n as usize].iter().copied().map(SlotsId).collect();
''')
    code=replace(code,'                        format!(\n                            "parameter ', '                    })?;', """
                        let mut dst=vec![0;p.name.len()+a.name.len()+96];
                        let end=cl_ffi::ffi::cl_components_parameter(p.name.as_bytes(),a.name.as_bytes(),pi as u64,most,&mut dst).unwrap();
                        assert_ne!(end,u32::MAX);
                        dst.truncate(end as usize);
                        String::from_utf8(dst).unwrap()
""")
    for v in 'psa':
        code=code.replace('format!("{def_name}::{}", '+v+'.name)','member(&def_name,&'+v+'.name,0,0)')
    code=code.replace('format!("{def_name}::action::{}", p.name)','member(&def_name,&p.name,1,0)')
    code=code.replace('format!("arg{idx}")','member("","",2,idx.try_into().unwrap())')
    return code+'\n'+(here/'directory.rs').read_text()+(here/'file_names.rs').read_text()
