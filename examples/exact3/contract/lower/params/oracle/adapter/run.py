"""Install forwarding bodies only in an isolated copy of the reference."""
from pathlib import Path
import collections, json, os, re, shutil, subprocess
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import skip
adapter=Path(__file__).resolve().parent

def install(lower,tree,overlay,log=None):
    required=skip.required(adapter)
    replaced=[]
    def replace(module,bindings):
        path=lower/(module+'.rs')
        original=path.read_text()
        content=original
        src=(adapter/(bindings+'.rs')).read_text()
        for part in re.finditer(r'(?ms)^(?:pub(?:\(crate\))? )?fn (\w+)\b.*?^}',src):
            name=part[1]
            pattern=r'(?ms)^(?:pub(?:\(crate\))? )?fn '+name+r'\b.*?^}'
            mark=f'{module}::{name}'
            traced=part[0].replace('{','{\n    cl_ffi::trace_once!("'+mark+'");',1)
            content,n=re.subn(pattern,lambda _:traced,content)
            assert n==1,name
            replaced.append(module+'::'+name)
        if '#[cfg(test)]' in original:
            assert content.endswith(original[original.index('#[cfg(test)]'):])
        path.write_text(content)
    replace('params','names')
    path=lower/'params.rs'
    replace('params','entries')
    replace('params','written')
    replace('params','metadata')
    shown=(adapter/'shown.rs').read_text()
    text,n=re.subn(r"(?ms)^pub struct Shown .*?^impl Shown .*?^}",lambda _:shown,path.read_text())
    assert n==1
    path.write_text(text)
    replaced.extend(['params::Shown::new','params::Shown::local','params::Shown::text'])
    method=(adapter/'resolve.rs').read_text()
    text,n=re.subn(r"(?ms)^pub struct Resolver<'a> .*?^impl<'a> Resolver<'a> .*?^}",lambda _:method,path.read_text())
    assert n==1
    path.write_text(text)
    replaced.extend("params::Resolver::"+name for name in ["new","resolve","names_a_param","lines"])
    text=path.read_text()
    a=text.index("pub struct Folded<'f>")
    b=text.index("/// [`folded`] over",a)
    text=text[:a]+(adapter/'checked.rs').read_text()+'\n'+text[b:]
    text=text.replace('folding.tokens.get(t.token.as_str()).copied()', 'folding.token(t.token.as_str())').replace('folding.icons.contains(name)','folding.pick(name,true).is_some()').replace('folding.tokens.get(name)','folding.token(name)')
    a=text.index('    let mut set_by:',text.index('pub fn folded_in('))
    b=text.index('        let refuse =',a)
    text=text[:a]+"""    for (t,(span,ranged)) in params.iter().zip(folded_sites(params,overridden,written)) {
        let p=&t.param;
"""+text[b:]
    text=text.replace('        let ranged = written.is_some() || set.is_none();','')
    replaced.append('params::Folded and folded_in lookups')
    path.write_text(text.replace('#[cfg(test)]',(adapter/'file.rs').read_text()+'\n'+(adapter/'probe.rs').read_text()+'\n#[cfg(test)]',1))
    path.write_text(path.read_text().replace("mod rewrite;", "mod rewrite;\npub(crate) mod live {\n"+(adapter/"live.rs").read_text()+"\n}",1))
    replaced.append('params::written_ranges probe tables')
    replace('params/rewrite','word')
    replace('params/rewrite','owner')
    # Keep the Rust AST visitor and replace only the reachability computation.
    path=lower/'params/rewrite.rs'
    s=path.read_text()
    start=s.index('    let mut out: Vec<(String, Vec<usize>)>',s.index('fn owners('))
    end=s.index('\n}',start)
    s=s[:start]+'''
        let (mut names,mut indices)=(Vec::new(),Vec::new());
        for (i,c) in file.components.iter().enumerate(){
            classes(&c.view,&mut names);
            indices.resize(names.len(),u32::try_from(i).unwrap());
        }
        grouped(&names,&indices)
    ''' + s[end:]
    s=s.replace('#[cfg(test)]',(adapter/'groups.rs').read_text()+'\n#[cfg(test)]',1)
    replaced.append('params/rewrite::owners grouping')
    # The component and owned-style collectors use the same read grammar.
    for name, section in [('s', 'fn read(c:'), ('text', 'pub fn unused(')]:
        start=s.index(name+'.split(|c: char|',s.index(section))
        end=s.index('.map(str::to_string)',start)
        assert 'starts_with(PREFIX)' in s[start:end]
        s=s[:start]+'param_words('+name+')'+s[end:]
        replaced.append('params/rewrite::'+name+' read words')
    begin=s.index('        let words = |text:',s.index('pub fn unused('))
    end=s.index('                errors.push(',begin)
    s=s[:begin]+"""
            let keys: Vec<_> = c.params.list.iter().map(|p|token_name(&identity,&p.name)).collect();
            let pairs = cl_ffi::pairs(keys.iter().zip(&c.params.list).map(|(k,p)|(k.as_str(),p.default.as_str())));
            let mut marks=vec![0;4*keys.len()];
            let mut missing=vec![0;keys.len()];
            let n=cl_ffi::cl_params_unused(&pairs,reached.join(" ").as_bytes(),&mut marks,&mut missing).unwrap();
            cl_ffi::trace_once!("params/rewrite::unused marks");
            for &index in &missing[..n as usize] {
                let p=&c.params.list[index as usize];
                {
    """ + s[end:]
    # Bind source operations to occurrence handles. Feed the original
    # Rust expression shapes through the same projection on both passes.
    a=s.index('fn source_parts(')
    b=s.index('\n}',a)+2
    s=s[:a]+s[b:]
    s=s.replace('use crate::LowerError;', 'use crate::LowerError;\nuse super::live;',1)
    a=s.index('fn texts(')
    b=s.index('fn walk(',a)
    c=s.index('\n}',b)+2
    walk=s[b:c].replace(', f)',', f, projection, here)')
    walk=walk.replace("f: &mut Visit<'_>) {", """f: &mut Visit<'_>, projection:&mut ParamVisits,parent:u32) {
        let scope=e.span().source_id;
        let here=projection.node(parent,scope,(value as u32)|((quoted as u32)<<1));
        // Descendants describe only the immediate edge. K propagates both bits.
        let (value,quoted)=(true,false);
    """).replace('f(s, at(', 'projection.leaf(here,scope,s, at(')
    walk=walk.replace('(false, false), None)),','(false, false), None),f),').replace('glued, start));','glued, start),f);')
    s=s[:a]+'\n'.join((adapter/name).read_text() for name in ['source_ids.rs','style_sources.rs','visit.rs'])+'\n'+walk+s[c:]
    a=s.index('    for s in &mut file.styles {',s.index('pub fn rewrite('))
    b=s.index('        if let Some(c) = owner',a)
    s=s[:a]+'''    let source=style_sources(file,&owners,&[]);
    let mut pending=file.styles.clone();
    for (index,s) in pending.iter_mut().enumerate() {
        let owner=file.components.get(source.owners[index] as usize);
'''+s[b:]
    s=s.replace('for a in &mut s.attrs {','for &attr in &source.attrs[index] { let a=&mut s.attrs[attr];')
    a=s.index('    for k in &mut file.keyframes',s.index('pub fn rewrite('))
    s=s[:a]+'''    let mut batch=live::Batch::new();
    for (original,proposed) in file.styles.iter().zip(pending){
        let mut values=proposed.attrs.into_iter();
        batch.group(&original.attrs,|_|Some((values.next().unwrap().value,false)));
    }
    let mut changed=batch.commit();
    for style in &mut file.styles{
        for a in &mut style.attrs{
            if let Some(e)=changed.next().unwrap(){a.value=e;}
        }
    }
    assert!(changed.next().is_none());
'''+s[a:]
    a=s.index('    file.styles',s.index('pub fn owned('))
    b=s.index('            names.then',a)
    s=s[:a]+'''    let source=style_sources(file,&owners,&[]);
    file.styles.iter().enumerate().filter_map(|(index,s)| {
            let i=source.owners[index] as usize;
            let _=file.components.get(i)?;
            let names=source.attrs[index].iter().any(|&j|!named_in(&mut s.attrs[j].value.clone()).is_empty());
'''+s[b:]
    s=s.replace('    for o in owned {\n        let Some(s) = file.styles.iter().find(|s| s.span == o.style) else {','''    let source=style_sources(file,&owners,owned);
    for (o,index) in owned.iter().zip(source.matches) {
        let Some(s)=file.styles.get(index as usize) else {''')
    a=s.index('    for (i, c)',s.index('pub fn unused('))
    s=s[:a]+'    let source=style_sources(file,&owners,&[]);\n'+s[a:]
    a=s.index('        for style in file.styles.iter().filter',a)
    b=s.index('                texts(',a)
    s=s[:a]+'''        for (index,style) in file.styles.iter().enumerate() {
            if source.owners[index] as usize!=i {continue;}
            for &attr in &source.attrs[index] {
                let a=&style.attrs[attr];
'''+s[b:]
    a=s.index('    let named =',s.index('fn rewrite_component('))
    b=s.index('    // A state',a)
    c=s.index('    for p in &mut c.params.list',b)
    d=s.index('    errors.extend(scope);',c)
    s=s[:a]+(adapter/'component_body.rs').read_text()+s[b:c]+s[d:]
    s=s.replace('fn rewrite_component(',(adapter/'component.rs').read_text()+'\nfn rewrite_component(',1)
    replaced.extend(['params/rewrite::class sources' ,'params/rewrite::scope checked visits'])
    path.write_text(s)
    replaced.append("params/rewrite::unused marks")
    replace('motion','motion')
    replace('var_tokens','vars')
    replace('var_tokens','refusal')
    replace('var_tokens','candidates')
    replace('scale','scale')
    with (lower/'scale.rs').open('a') as f:
        f.write((adapter/'columns.rs').read_text())
    # Fold and parse stay with Forma. Only the fold choice and the ordered
    # selections cross this adapter.
    path=lower/'motion.rs'
    s=path.read_text()
    a=s.index('fn rewrite(')
    b=s.index('\n}',a)+2
    s=s[:a]+(adapter/'motion_job.rs').read_text()+'\n'+(adapter/'template.rs').read_text()+s[b:]
    s=s.replace('    if !row(&a.name) || tokens.is_empty() {', '    if tokens.is_empty() {',1)
    s=s.replace("    let mut sites = Vec::new();\n    rewrite(&mut out.value, tokens, &mut sites);",
        "    let sites=crate::params::live::timed(&mut out,None,tokens);")
    s=s.replace("                        let mut found = Vec::new();\n                        rewrite(&mut value, tokens, &mut found);",
        "                        let mut argument=Attr{value,..a.clone()};\n                        let found=crate::params::live::timed(&mut argument,Some(name),tokens);")
    assert s.count('::live::timed(')==2
    a=s.index('pub(crate) fn attrs(')
    b=s.index('\n}',a)+2
    s=s[:a]+(adapter/'motion_attrs.rs').read_text()+s[b:]
    a=s.index('    let mut rows = |list:',s.index('pub fn substitute('))
    b=s.index('    for s in &mut file.styles',a)
    s=s[:a]+"""
    let mut batch=crate::params::live::Batch::new();
    let mut rows = |list:&mut Vec<Attr>,sites:&mut Vec<Site>| {
        stage_rows(&mut batch,list,tokens,|a,found|{
            sites.extend(found.into_iter().map(|(span,tokens)|Site{
                span,attr:a.name.clone(),component:None,tokens,
            }));
        });
    };
"""+s[b:]
    a=s.index('    sites\n}',s.index('pub fn substitute('))
    s=s[:a]+"""
    let mut edits=batch.commit();
    for style in &mut file.styles {apply_rows(&mut style.attrs,&mut edits);}
    for frame in file.keyframes.iter_mut().flat_map(|k|&mut k.frames) {apply_rows(&mut frame.attrs,&mut edits);}
    for c in &mut file.components {apply_nodes(&mut c.view,&mut edits);}
    assert!(edits.next().is_none());
"""+s[a:]
    replaced.append('motion::substitute and attrs staged publication')
    replaced.append('motion::rewrite template')
    s=s.replace('crate::theme::packages::merge(parsed_design.clone(), packages).0','crate::var_tokens::merged_design(parsed_design.clone(), packages)')
    begin=s.index('    let mut folded_for_motion:')
    end=s.index('    let var_tokens =',begin)
    s=s[:begin]+"""
        let inputs=[design.is_some(),design_parsed,!packages.is_empty(),merged.is_some(),!params.is_empty(),theme.is_some()];
        let request=motion_phase(inputs,None);
        let folding=match request {
            1|2=>{
                let mut d=if request==1 {merged.unwrap()} else {forma::Design::default()};
                crate::params::add_to(&mut d,params,components);
                crate::theme::stand_in_profiles(&mut d);
                forma::check_design(d,crate::theme::vocab_ref()).ok()
            }
            3=>None,
            _=>unreachable!(),
        };
        let motion_tokens=folding.as_ref().map(motion_projection).unwrap_or_default();
        let done=if request==3 {request} else {motion_phase(inputs,Some(folding.is_some()))};
        let reusable=match done {3=>None,4=>Some(folding.as_ref().unwrap()),_=>unreachable!()};
""" + s[end:]
    path.write_text(s.replace('#[cfg(test)]',"use crate::params::Folded;\n"+(adapter/'fold.rs').read_text()+'\n#[cfg(test)]',1))
    replaced.extend(["motion::tokens selection","motion::tokens_and_var_tokens policy"])
    path=lower/'var_tokens.rs'
    s=path.read_text()
    s=s.replace('    tokens: Option<Tokens>,','    job: [u32;7],\n    tables: Vec<Tokens>,',1)
    s=s.replace('    cx.var_design = Some(Noted {','''    cx.var_design = Some(Noted {
        job:note_sources(design.is_some(),!file.package_designs.is_empty(),file.theme.is_some()),''',1)
    s=s.replace('        tokens: None,','        tables: Vec::new(),',1)
    begin=s.index('    let tokens = noted.tokens')
    end=s.index('    let (mut out, mut refused)',begin)
    s=s[:begin]+'    let tokens=noted_names(noted);\n'+s[end:]
    begin=s.index('fn is_carried_candidate(')
    end=s.index('/// Rewrite carried',begin)
    s=s[:begin]+(adapter/'storage.rs').read_text()+'\n'+(adapter/'carry.rs').read_text()+'\n'+s[end:]
    a=s.index('            let literal = |e:',s.index('fn own_literals('))
    b=s.index('        })\n    }',a)
    s=s[:a]+'''            let mut doc=live::View::new();
            doc.project(self.file.components.iter().chain(&self.file.members).map(|c|c.view.as_slice()),tags::style);
            doc.scan(true,&[]).into_iter().map(|(_,s,_)|s).collect()
'''+s[b:]
    s=s.replace('use crate::{tags, LowerError};','use crate::{tags, LowerError};\nuse crate::params::live;')
    for view in ['view','&checked.expanded.root.view']:
        original='None' if view=='view' else 'Some(checked.file)'
        begin=s.index('    let has_candidate = Node::walk('+view+')')
        end=s.index('    if !has_candidate {',begin)
        s=s[:begin]+f'''    let selected=carried_visits({view},own,{original});
    let mut visits=selected.iter().copied().peekable();
    let mut ordinal=0u32;
    if selected.is_empty() {{'''+s[end+len('    if !has_candidate {'):]
    s=s.replace('for a in attrs.iter_mut().filter(|a| is_carried_candidate(a, own)) {','''for a in attrs.iter_mut() {
            let current=ordinal;
            ordinal+=1;
            if visits.peek()!=Some(&current) {continue;}
            visits.next();''')
    s=s.replace('std::collections::BTreeSet<Span>', 'Vec<Span>')
    begin=s.index('            let fresh: Vec<_> = out')
    end=s.index('            said.extend',begin)
    s=s[:begin]+'''            let extra=out.fallbacks.iter().map(|x|x.0).collect::<Vec<_>>();
            let rows=(1..=extra.len()).flat_map(|i|{
                let end=u32::try_from(own.len()+i).unwrap();
                [1,end,end]
            }).collect::<Vec<_>>();
            let fresh=carried_ids(own,&extra,&rows).into_iter().map(|i|out.fallbacks[i as usize].clone())
                .filter(|(span,_)|!said.contains(span)).collect::<Vec<_>>();
''' + s[end:]
    for view in ['view','&mut next.expanded.root.view']:
        a=s.index('    rewrite_element_attrs('+view+', &mut |attrs| {',s.index('pub(crate) fn carry_view('))
        b=s.index('    });',a)+len('    });')
        fresh=''
        attach=''
        if view!='view':
            fresh='if refused.is_none(){\n'+s[s.index('            let extra=',a):s.index('            fallbacks.extend(fresh);',a)]+'            fallbacks.extend(fresh);\n            }'
            attach='carried_rows.push(a.clone());'
        s=s[:a]+f"""
    let mut batch=live::Batch::elements();
    rewrite_element_attrs({view}, &mut |attrs| {{
        batch.group(attrs,|a| {{
            let current=ordinal;
            ordinal+=1;
            if visits.peek()!=Some(&current) {{return None;}}
            visits.next();
            let mut written=a.value.clone();
            let (mut out,mut refused)=(Rewritten::default(),None);
            value(&mut written,tokens,Mode::Row,&mut out,&mut refused);
            {fresh}
            Some((written,refused.is_some()))
        }});
    }});
    assert!(visits.next().is_none());
    let mut changes=batch.commit();
    rewrite_element_attrs({view},&mut |attrs| {{
        for a in attrs {{
            if let Some(e)=changes.next().unwrap() {{
                a.value=e;
                {attach}
            }}
        }}
    }});
    assert!(changes.next().is_none());"""+s[b:]
    replaced.extend(['var_tokens::note and lazy publication','var_tokens::carry and carry_view membership'])
    begin=s.index('            let names = folding')
    end=s.index('            return Tokens',begin)
    s=s[:begin]+"""
                let decls=folding.design.tokens.iter().map(|d|d.name.value.clone()).collect::<Vec<_>>();
                let names=variable_projection(&decls,Some(folding),true);
    """ + s[end:]
    s=s.replace('crate::theme::packages::merge(own, packages).0','merged_design(own, packages)')
    begin=s.index('        let kinds = forma::check_design(merged,')
    end=s.index('        Tokens {',begin)
    s=s[:begin]+"""
        let fold=forma::check_design(merged,crate::theme::vocab_ref()).ok();
        let names=variable_projection(&names,fold.as_ref(),false);
    """ +s[end:]
    s=s.replace('#[cfg(test)]',(adapter/'package.rs').read_text()+'\n#[cfg(test)]',1)
    replaced.append("var_tokens::merged_design")
    path.write_text(s.replace('#[cfg(test)]',"use crate::params::Folded;\n"+(adapter/'declarations.rs').read_text()+'\n#[cfg(test)]',1))
    replaced.append("var_tokens::Tokens::from_parsed selection")
    for name in ['motion','params','params/rewrite','scale','var_tokens']:
        src=Path('contract/lower/src')/(name+'.rs')
        original=(tree/src).read_text()
        if '#[cfg(test)]' in original:
            assert (overlay/src).read_text().endswith(original[original.index('#[cfg(test)]'):])

    if log is not None: log.extend(replaced)
    return required,(adapter/'abi.rs').read_text()

if __name__=='__main__':
    work=Path.cwd()
    tree=Path(os.environ['RUST_TREE']).resolve()
    overlay=work/'adapter-tree'
    if overlay.exists():
        shutil.rmtree(overlay)
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    lower=overlay/'contract/lower/src'
    replaced=[]
    required,_=install(lower,tree,overlay,replaced)
    # Emit receipts only after the generated unsafe call returns success.
    # The earlier wrapper traces identify callers and cannot prove execution.
    abi=(work/'abi/params.rs').read_text()
    abi,count=re.subn(r'(?m)(    let st = unsafe \{ laser_(cl_(?:params|var_tokens|scale|motion)_\w+)\(.*\n    LaserError::from_status\(st\)\?;)',
                      lambda m:m[1]+'\n    crate::trace_once!("ffi::'+m[2]+'");',abi)
    if count < len(required):
        raise RuntimeError("Missing post-call instrumentation")
    (work/'forward.rs').write_text(abi+'\n'+(adapter/'abi.rs').read_text())
    ffi=work/'libcl_ffi.rlib'
    subprocess.run(['rustc','--edition=2024','--crate-type=rlib','--crate-name','cl_ffi',
                    work/'forward.rs','-O','-L',work,'-l','static=params','-o',ffi],
                   cwd=overlay,check=True)
    flags=f'-L dependency={work} --extern cl_ffi={ffi}'
    env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,RUST_TEST_THREADS='2')
    # The CLI explicitly distinguishes source directories from paths with
    # a "target" component. Use the same fixture root as the Rust control.
    if 'CL_FIXTURE_ROOT' in env:
        env['TMPDIR']=env['CL_FIXTURE_ROOT']
    suites={}
    for name in ['contract-lower','exact-core-eval','contract']:
        cmd=['cargo','test','--offline','--locked','-p',name]
        log=work/(name+'.log')
        trace=work/(name+'.trace')
        trace.unlink(missing_ok=True)
        env['CL_PARAMS_TRACE']=str(trace)
        if name=='contract': cmd.append('--no-fail-fast')
        with log.open('w') as stream:
            result=subprocess.run(cmd,cwd=overlay,env=env,stdout=stream,stderr=subprocess.STDOUT)
        text=log.read_text()
        if result.returncode:
            broken=dict(command=' '.join(cmd),exit=result.returncode,
                        test_failures=re.findall(r'(?m)^test (.*?) \.\.\. FAILED$', text),
                        targets=re.findall(r'(?m)^error: test failed, to rerun pass (.*)$', text),
                        aborted='fatal runtime error: stack overflow' in text,
                        counts_complete=False,
                        observed=collections.Counter(trace.read_text().splitlines()) if trace.exists() else {})
            (work/'integration.json').write_text(json.dumps(dict(suites=suites,replaced=replaced,failed_suite=broken)))
            print(text[-4000:],flush=True)
            raise SystemExit(result.returncode)
        totals=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
        passed,failed,ignored=[sum(map(int,col)) for col in zip(*totals)]
        assert passed>0 and failed==0
        receipts=set(trace.read_text().splitlines())
        expected={'ffi::'+key for key, suites in required.items() if name in suites}
        if expected-receipts:
            raise RuntimeError(f'{name} skipped K calls {sorted(expected-receipts)}')
        suites[name]=dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored,
                          traced_processes=collections.Counter(trace.read_text().splitlines()))
        print(name,suites[name],flush=True)
        (work/'integration.json').write_text(json.dumps(dict(suites=suites,replaced=replaced)))
    (work/'integration.json').write_text(json.dumps(dict(suites=suites,replaced=replaced)))
