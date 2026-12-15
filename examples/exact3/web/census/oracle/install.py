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
    src = splice(src, 'pub fn check_session(', "enum Source", Path('oracle/adapter/session.rs').read_text())
    src = splice(src, 'pub(crate) fn omit_native_hatch_props(', 'fn authored_hatches(', '')
    src = splice(src, '            let diagnostic = |why: String|', '\n        }\n    }\n    Ok(())',
                 Path('oracle/adapter/snapshot.rs').read_text())
    src = replace(src, 'let (message, fix) = match word {',
                  '''let choice = k::web_census_hatch(true,word.is_some(),
                word.is_some_and(|w| plan.handles_hatch(w,"web"))).unwrap();
            let (message,fix) = match (choice,word) {''')
    src = replace(src,'Some(word) if plan.handles_hatch(word, "web") => {','(2,Some(word)) => {')
    src = replace(src,'Some(_) => continue,','(1,Some(_)) => continue,')
    src = replace(src,'None => (\n                    "A hatch','_ => (\n                    "A hatch')
    admission.write_text(src+'\n'+Path('oracle/adapter/admission.rs').read_text())
    src = census.read_text()
    src = splice(src,'        self.sites\n','\n    }','''        let sites: Vec<_> = self.sites.iter().map(|s| u8::from(s["origins"].get("omitted").is_some())).collect();
        k::web_census_omitted(false,&sites).unwrap()''')
    src = replace(src, 'self.keep_omitted_style_reader || self.has_omitted_styles()',
                  'k::web_census_omitted(self.keep_omitted_style_reader,&[u8::from(self.has_omitted_styles())]).unwrap()')
    for field,destination in [('emitted',1),('document_handlers',2)]:
        src = replace(src, f"pub {field}: BTreeMap<String, BTreeSet<&'static str>>",
                      f'pub {field}: CensusLog<{destination}>')
    src += '\n'+Path('oracle/adapter/emissions.rs').read_text()
    src = replace(src,'expected: BTreeSet<String>', 'expected: Vec<String>')
    src = replace(src,'pub refusals: BTreeMap<(String, String, Option<CommandSite>), exact_diag::Diagnostic>',
                  'pub refusals: CensusRefusals')
    src = splice(src,'        self.refusals\n            .entry((site.clone()', '\n    }',
                 '''        let d = refusal(STATIC,message.clone(),"Remove the named requirement or add its web lowering").actual(site.clone());
        self.refusals.retain((site,message,command),d,false);''')
    src = splice(src,'        self.refusals\n            .entry((owner,', '\n    }',
                 '        self.refusals.retain((owner,diagnostic.message.clone(),None),diagnostic,false);')
    src = splice(src,'        let mut binding_nodes = None;', '\n    }', Path('oracle/adapter/diagnostics.rs').read_text())
    src = splice(src,'        match result {','\n    }','''        let choice = k::web_census_take(result.is_ok(),0,1).unwrap();
        match (choice,result) {
            (0,Ok(value)) => value,
            (1,Err(why)) => { self.refuse(site,why); placeholder }
            _ => unreachable!(),
        }''')
    src += '\n'+Path('oracle/adapter/refusals.rs').read_text()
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
