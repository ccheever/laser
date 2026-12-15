from pathlib import Path

def replace(src, before, after):
    assert src.count(before) == 1, before
    return src.replace(before,after)

def splice(src, start, end, body):
    a = src.index(start)
    return src[:a]+body+src[src.index(end,a):]

def install(admission, census):
    src = admission.read_text()
    for name in ['compile_refusal','authored_data','account_refusal','repeated','reject']:
        first = ('fn ' if name=='reject' else 'pub(crate) fn ')+name+'('
        a = src.index(first)
        src = src[:a]+src[src.index('\n}\n',a)+3:]
    src = splice(src,'    if !live && (snapshot || !style_candidate)', '\n}',
                 Path('oracle/adapter/requirements.rs').read_text())
    src = splice(src,'                !crate::projection::props::inert_binding','\n            });',
                 '''                k::web_census_binding(crate::projection::props::inert_binding(&b),
                    crate::projection::props::dataset(&b),crate::bindings::fixed_style(plan,&b),
                    crate::active::reads_state(plan,b.expr)).unwrap()''')
    src = splice(src,'        if active\n','            let d = refusal(',
                 '''        if k::web_census_static(!node.handlers.is_empty(),active,
            repeated(plan,node.parent,node.arm),crate::bindings::dead_length_site(plan,&node)).unwrap() {
''')
    src = replace(src,'w.id == crate::app_data::types::SKIPPED.name',
                  'k::web_census_warning(w.id.as_bytes()).unwrap()')
    src = splice(src,'    let path = entry.file_name()', '    let compiled = match',
                 '''    let orig = entry.to_string_lossy();
    let base = root.to_string_lossy();
    let name = entry.file_name().unwrap_or_default().to_string_lossy();
    let mut dst = vec![0; orig.len() + base.len() + name.len() + 1];
    let n = k::web_check_source(orig.as_bytes(),base.as_bytes(),name.as_bytes(),&mut dst).unwrap();
    let path = std::path::PathBuf::from(census_text(&dst,n));
    let entry = path.as_path();
''')
    src = splice(src,'    let parent = root.parent()', '    for range in findings',
                 '''    let sources: std::collections::BTreeMap<_, _> = compiled.1.compiled_sources()
        .filter_map(|(file,_)| {
            let value = file.to_string_lossy();
            let key = k::web_check_session(base.as_bytes(),value.as_bytes()).unwrap();
            if key<0 { return None; }
            Some((std::path::PathBuf::from(&value[(key>>32) as usize..]),
                  std::path::PathBuf::from(&value[key as u32 as usize..])))
        }).collect();
''')
    src = replace(src,'props::hatch_word(plan, h.expr).is_some_and(|word| !plan.handles_hatch(word, "web"))',
                  '''let word=props::hatch_word(plan,h.expr);
            k::web_census_hatch(true,word.is_some(),word.is_some_and(|w| plan.handles_hatch(w,"web"))).unwrap()==1''')
    admission.write_text(src+'\n'+Path('oracle/adapter/admission.rs').read_text())
    src = census.read_text()
    src = splice(src,'        self.sites\n','\n    }','''        let sites: Vec<_> = self.sites.iter().map(|s| u8::from(s["origins"].get("omitted").is_some())).collect();
        k::web_census_omitted(false,&sites).unwrap()''')
    src = replace(src, 'self.keep_omitted_style_reader || self.has_omitted_styles()',
                  'k::web_census_omitted(self.keep_omitted_style_reader,&[u8::from(self.has_omitted_styles())]).unwrap()')
    src = replace(src,'d.actual = Some(format!("{kind} `{name}` ({site})"));',
                  '''let mut dst = vec![0; name.len()+site.len()+16];
                            let n = k::web_census_label(kind=="style",name.as_bytes(),site.as_bytes(),&mut dst).unwrap();
                            d.actual = Some(String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap());''')
    src = splice(src,'        #[cfg(test)]\n        let errors = if self.first_expression_refusal','\n        value\n',
                 '''        #[cfg(test)]
        let first = self.first_expression_refusal;
        #[cfg(not(test))]
        let first = false;
        for (i,error) in errors.into_iter().enumerate() {
            let decision = k::web_census_expression(action.is_some(),error.command_pc.is_some(),i.try_into().unwrap(),first).unwrap();
            if decision==0 { continue; }
            let command = if decision==2 { action.zip(error.command_pc) } else { None };
            self.refuse_at(site.into(),error.message,command);
        }''')
    src = splice(src,'        let bytes = source.len();','\n    }',
                 '''        let mut counts=[self.url_bytes.get() as u64,self.url_writes.get() as u64,self.max_single_write_bytes.get() as u64];
        assert!(k::web_census_work(source.len() as u64,&mut counts).unwrap());
        self.url_bytes.set(counts[0].try_into().unwrap());
        self.url_writes.set(counts[1].try_into().unwrap());
        self.max_single_write_bytes.set(counts[2].try_into().unwrap());''')
    census.write_text(src)
