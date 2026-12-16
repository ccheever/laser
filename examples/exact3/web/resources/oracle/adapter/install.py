"""Isolate the overlay, leaving the pinned crate and all its tests unchanged."""
from pathlib import Path as P
import shutil, os, re, subprocess, json
here=P(__file__).resolve().parent
work=P(os.environ['TMPDIR'])
rust=P(os.environ['RUST_TREE'])
tree=work/'linked'

def patch(s,first,last,replacement):
    i=s.index(first)
    j=s.index(last,i)
    return s[:i]+replacement+s[j:]

def prepare():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    web=tree/'web'
    src=web/'src'
    original=rust/'web/src'
    shutil.copy(here.parents[2]/'shared/adapter/style_parts.rs',src/'resource_css.rs')
    shutil.copy(here/'resource_heading.rs',src)
    shutil.copy(here/'closure.rs',src/'resource_closure.rs')
    shutil.copy(here.parents[2]/'shared/adapter/plan_view.rs',src)
    shutil.copy(original/'resource_heading.rs',src/'resource_original.rs')
    shutil.copy(here/'seams.rs',src/'resource_seams.rs')
    lib=(original/'lib.rs').read_text()
    (src/'lib.rs').write_text(lib+'\nextern crate resources_abi;\nextern crate resource_styles;\nmod resource_css;\nmod plan_view;\nmod resource_closure;\n#[cfg(test)] mod resource_original;\n#[cfg(test)] mod resource_seams;\n')
    build=(rust/'web/build.rs').read_text()
    (web/'build.rs').write_text(build.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("WEB_RESOURCES"));
    println!("cargo:rerun-if-changed={}/libresources_abi.rlib",env!("WEB_RESOURCES"));'''))
    body=(original/'resource.rs').read_text()
    for name in ['quote','shadow_binding','key_expr','each_runtime','repeat_keys_qualified']:
        start=body.index('pub(crate) fn '+name+'(')
        body=body[:start]+body[body.index('\n}',start)+2:]
    for name in ['default_css','base','img_auto']:
        i=body.index('        if !'+name+'.is_empty() {',body.index('let default_css ='))
        j=body.index('\n        }',i)+10
        assert 'style_parts.static_css.push(quote(' in body[i:j]
        body=body[:i]+body[j:]
    body=body.replace('let style_prefix_len = style_parts.static_css.len();',"""
        let defaults=quote(default_css);
        let reset=quote(&base);
        let auto=quote(img_auto);
        let mut prefix=[0;1];
        let mut stored=vec![0;defaults.len()+reset.len()+auto.len()+24];
        let written=crate::resource_styles::web_resource_style_prefix(defaults.as_bytes(),reset.as_bytes(),
            auto.as_bytes(),&mut prefix,&mut stored).map_err(|e|format!("{e:?}"))?;
        stored.truncate(usize::try_from(written).map_err(|_|format!("resource style ABI {written}"))?);
        let (static_css,_,_)=crate::resource_css::split(crate::resource_css::unflat(&stored));
        style_parts.static_css=static_css;
        let style_prefix_len=prefix[0] as usize;
    """)
    body=patch(body,'    rows.sort_by_key(', '    let mut initializers', '''
    let root = parent.is_none() && arm.is_none();
    let mut order=Vec::with_capacity(rows.len());
    let mut texts=Vec::with_capacity(rows.len()+1);
    for (position,row) in &rows {
        order.push(u32::try_from(*position).unwrap());
        texts.push(row.as_str());
    }
''')
    body=patch(body,'    if !initializers.is_empty() {','\n}\npub(crate) fn slots', '''
    let init=initializers.join(",");
    texts.push(&init);
    fields(&texts,&[],|v|{
        let (init,values)=v.split_last().unwrap();
        let mut ends=Vec::with_capacity(values.len());
        let mut data=String::new();
        for row in values {
            data.push_str(row);
            ends.push(u32::try_from(data.len()).map_err(|e|e.to_string())?);
        }
        draft(data.len()+init.len()+ends.len()+4,|dst|
            web_resource_children(&order,&ends,data.as_bytes(),init.as_bytes(),lazy_window.is_some() as u8,dst).unwrap())
    })''')
    body=patch(body,'                let encoded = value.bytes()', '\n            }\n            format!(', '''
                let name=plan.str(plan.fetch_parts[part.0 as usize].name);
                url=draft(url.len()+value.len(),|dst|
                    web_resource_substitute(url.as_bytes(),name.as_bytes(),value.as_bytes(),dst).unwrap())?;''')
    body=patch(body,'            format!(\n                "({{method:', '\n        };\n        let gate', '''
            let method=plan.str(fetch.method);
            fields(&[method,&url],&[0,1],|v|{ let (method,url)=(v[0],v[1]); let mut scratch=vec![0;6*url.len().max(method.len())+2];
            draft(url.len()+64,|dst|web_resource_request(0,method.as_bytes(),url.as_bytes(),&mut scratch,dst).unwrap())})?''')
    body=body.replace('format!("({})([{args}])", sources::request(plan, fetch)?)','''{
                let function=sources::request(plan,fetch)?;
                fields(&[&function,&args],&[],|v|draft(v[0].len()+v[1].len()+8,|dst|web_resource_request(1,v[0].as_bytes(),v[1].as_bytes(),&mut [],dst).unwrap()))?
            }''')
    body=patch(body,'        let source = if extended {','        let key = format!("resource ','''
        let source=plan.str(r.source);
        let gate=crate::mutation::resource_gate(&gate,&initial);
        let decoder=decode(plan,r.ty,&sources::selected(plan,fetch.pointer,"v"),extended.then(||plan.str(r.name)))?;
        js.push_str(&fields(&[source,&initial,&gate,&decoder,&request],&[0],|v|{
        let (source,initial,gate,decoder,request)=(v[0],v[1],v[2],v[3],v[4]);
        let mut scratch=vec![0;6*source.len()+2];
        draft(request.len()+decoder.len()+128,|dst|
            web_resource_row(extended as u8,source.as_bytes(),initial.as_bytes(),gate.as_bytes(),decoder.as_bytes(),request.as_bytes(),&mut scratch,dst).unwrap())})?);
''')
    body=body.replace('js.push_str(&format!("let s{id}={init};"));','''js.push_str(&fields(&[&init],&[],|v|draft(v[0].len()+20,|dst|web_resource_slot(id.try_into().unwrap(),v[0].as_bytes(),dst).unwrap()))?);''')
    body=patch(body,'    let template =\n        crate::routes::select_template(RUNTIME,','    let template = request_mount(','''
    let template=draft(RUNTIME.len(),|dst|web_resource_template(turned as u8,sources::can_reask(plan) as u8,dst).unwrap())?;
''')
    for name in ['link_color','live','independent_turns','ordinary_live','independent_live','has_live_style','transactional_fact']:
        start=body.index('fn '+name+'(')
        start=body.rfind('\n',0,start)+1
        body=body[:start]+body[body.index('\n}',start)+2:]
    start=body.index("pub(crate) fn slots<'a>")
    body=body[:start]+body[body.index('\n}',start)+2:]
    from adapter.script import install
    body=install(body,patch)
    import views
    body=views.install(body,patch)
    import decisions
    body=views.order(decisions.install(body,patch),patch)
    import fragments
    body=fragments.install(body,(original/'resource.rs').read_text())
    (src/'resource.rs').write_text(body+'\n'+(here/'resource.rs').read_text()+'\n'+(here/'live.rs').read_text()+'\n'+(here/'transport.rs').read_text())
    subprocess.run(['rustfmt','--edition','2021','--config','skip_children=true',src/'resource.rs'],check=True)
    # Observe successful returns at the FFI boundary. A Rust-only adapter
    # cannot earn a trace by returning a plausible string from draft().
    abi=(work/'webresources.rs').read_text()
    success='LaserError::from_status(st)?;'
    assert success in abi
    abi=abi.replace(success,success+' crate::observe_call();')
    (work/'observed.rs').write_text(abi+'\n'+(here/'trace.rs').read_text())
    subprocess.run(['rustc' ,'--edition=2021','-O','--crate-type=rlib','--crate-name','resources_abi',
                    '-L','native='+str(work),'-l','static=resources',work/'observed.rs','-o',work/'libresources_abi.rlib'],check=True)

def suite(label,package,args):
    fixture_env={}
    for name in ('LATE_RESOURCE','RESOURCE_REUSE'):
        target=work/(label+'-'+name)
        target.mkdir(exist_ok=True)
        fixture_env['EXACT_'+name+'_DIR']=str(target)
        fixture_env['EXACT_'+name+'_ORIGIN']='http://127.0.0.1:8080'
    command=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args]
    print(label,*command,flush=True)
    log=work/(label+'.log')
    trace=work/(label+'.calls')
    trace.write_text('')
    with log.open('w') as out:
        p=subprocess.run(command,cwd=tree,env=dict(os.environ,WEB_RESOURCES=str(work),RUST_TEST_THREADS='2',RESOURCE_TRACE=str(trace),**fixture_env),
                         stdout=out,stderr=subprocess.STDOUT)
    data=log.read_text()
    totals=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',data,re.M)
    counts=[sum(map(int,x)) for x in zip(*totals)]
    tests=re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)\b',data,re.M)
    names={name for name,status in tests if status!='ignored'}
    failed=sorted(name for name,status in tests if status=='FAILED')
    called=set(trace.read_text().splitlines())
    if (not counts or not counts[0] or counts[1]!=len(failed) or
        p.returncode!=(101 if failed else 0) or 'could not compile' in data or
        'process didn\'t exit successfully' in data):
        raise RuntimeError(label+'\n'+data[-2500:])
    return dict(exit=p.returncode,counts=counts,command=command,failed=failed,
                observed=sorted(names & called),unobserved=sorted(names-called),
                compiler_pin=os.environ['K_PIN'])

def covers_bar(outcome,expected):
    return bool(expected) and outcome['counts']==[len(expected),0,0] and not outcome['unobserved'] and set(outcome['observed'])==expected

def integrate(mode):
    package='exact-static-web'
    suites={'bar':(package,['--test','bar','--','--include-ignored'])}
    if mode in ('integrate','feed'):
        suites['feed']=(package,['--test','feed','--','--include-ignored'])
    if mode=='integrate':
        suites.update({
            'focused':(package,['--lib','--','--include-ignored','resource::resource_tests::']),
            'fixtures':(package,['--test','source_state','--test','resource_reuse','--','--include-ignored']),
            'exact-web-routes-check':('exact-web-routes-check',[]),
            package:(package,[])})
    import sys
    sys.path.insert(0,str(here.parent))
    from strings import compare
    results={'strings':compare(work)}
    output=work/'overlay.json'
    def record(label,package,args):
        results[label]=suite(label,package,args)
        output.write_text(json.dumps(results,indent=2)+'\n')
        if mode=='integrate': shutil.copyfile(output,'integration.json')
    # Restore the original package after the private vector harvest.
    for name in ('build.rs','src/lib.rs','src/resource.rs','src/resource_heading.rs'):
        original=rust/'web'/name
        if original.read_bytes()!=(tree/'web'/name).read_bytes():
            shutil.copyfile(original,tree/'web'/name)
    for name,args in suites.items(): record('rust-'+name,*args)
    expected=set(re.findall(r'#\[test\]\s*fn (\w+)\(', (rust/'web/tests/bar.rs').read_text()))
    stock=results['rust-bar']
    assert set(stock['unobserved'])==expected and stock['counts']==[len(expected),0,0]
    assert not covers_bar(stock,expected)
    import styles
    results['styles']=styles.prove()
    prepare()
    for name,args in suites.items(): record(name,*args)
    if mode=='integrate':
        record('seams',package,['--lib','--','web_resource_seams'])
        assert not results['seams']['exit'] and not results['seams']['unobserved']
    overlay=results['bar']
    assert covers_bar(overlay,expected),overlay
    # Substitute the passing stock result for each case independently.
    # Other tests' observations must not suffice to earn that case.
    refused=[]
    for name in stock['unobserved']:
        bypass=dict(overlay,observed=sorted(expected-{name}),unobserved=[name])
        assert not covers_bar(bypass,expected)
        refused.append(name)
    overlay['stock_substitutions_refused']=refused
    output.write_text(json.dumps(results,indent=2)+'\n')
    if mode=='integrate': shutil.copyfile(output,'integration.json')
    for name in suites:
        before,after=results['rust-'+name],results[name]
        for key in ('counts','failed','exit'):
            assert before[key]==after[key],(name,key,before[key],after[key])
        assert set(before['unobserved'])==set(after['observed']+after['unobserved']),name

if __name__=='__main__':
    import sys
    integrate(sys.argv[1] if len(sys.argv)>1 else 'integrate')
