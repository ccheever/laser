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
    shutil.copy(here/'resource_heading.rs',src)
    shutil.copy(here/'closure.rs',src/'resource_closure.rs')
    shutil.copy(here.parents[2]/'shared/adapter/plan_view.rs',src)
    shutil.copy(original/'resource_heading.rs',src/'resource_original.rs')
    shutil.copy(here/'seams.rs',src/'resource_seams.rs')
    lib=(original/'lib.rs').read_text()
    (src/'lib.rs').write_text(lib+'\nextern crate resources_abi;\nmod plan_view;\nmod resource_closure;\n#[cfg(test)] mod resource_original;\n#[cfg(test)] mod resource_seams;\n')
    build=(rust/'web/build.rs').read_text()
    (web/'build.rs').write_text(build.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("WEB_RESOURCES"));
    println!("cargo:rerun-if-changed={}/libresources_abi.rlib",env!("WEB_RESOURCES"));'''))
    body=(original/'resource.rs').read_text()
    for name in ['quote','shadow_binding','key_expr','each_runtime','repeat_keys_qualified']:
        start=body.index('pub(crate) fn '+name+'(')
        body=body[:start]+body[body.index('\n}',start)+2:]
    body=patch(body,'    rows.sort_by_key(', '    let mut initializers', '''
    let root = parent.is_none() && arm.is_none();
    let mut order=vec![];
    let mut ends=vec![];
    let mut data=String::new();
    for (position, row) in rows {
        order.push(u32::try_from(position).unwrap());
        data.push_str(&row);
        ends.push(u32::try_from(data.len()).unwrap());
    }
''')
    body=patch(body,'    if !initializers.is_empty() {','\n}\npub(crate) fn slots', '''
    let init=initializers.join(",");
    draft(data.len()+init.len()+ends.len()+4,|dst|
        web_resource_children(&order,&ends,data.as_bytes(),init.as_bytes(),lazy_window.is_some() as u8,dst).unwrap())''')
    body=patch(body,'                let encoded = value.bytes()', '\n            }\n            format!(', '''
                let name=plan.str(plan.fetch_parts[part.0 as usize].name);
                url=draft(url.len()+value.len(),|dst|
                    web_resource_substitute(url.as_bytes(),name.as_bytes(),value.as_bytes(),dst).unwrap())?;''')
    body=patch(body,'            format!(\n                "({{method:', '\n        };\n        let gate', '''
            let method=plan.str(fetch.method);
            let mut scratch=vec![0;6*url.len().max(method.len())+2];
            draft(url.len()+64,|dst|web_resource_request(0,method.as_bytes(),url.as_bytes(),&mut scratch,dst).unwrap())?''')
    body=body.replace('format!("({})([{args}])", sources::request(plan, fetch)?)','''{
                let function=sources::request(plan,fetch)?;
                draft(function.len()+args.len()+8,|dst|web_resource_request(1,function.as_bytes(),args.as_bytes(),&mut [],dst).unwrap())?
            }''')
    body=patch(body,'        let source = if extended {','        let key = format!("resource ','''
        let source=plan.str(r.source);
        let gate=crate::mutation::resource_gate(&gate,&initial);
        let decoder=decode(plan,r.ty,&sources::selected(plan,fetch.pointer,"v"),extended.then(||plan.str(r.name)))?;
        let mut scratch=vec![0;6*source.len()+2];
        js.push_str(&draft(request.len()+decoder.len()+128,|dst|
            web_resource_row(extended as u8,source.as_bytes(),initial.as_bytes(),gate.as_bytes(),decoder.as_bytes(),request.as_bytes(),&mut scratch,dst).unwrap())?);
''')
    body=body.replace('js.push_str(&format!("let s{id}={init};"));','''js.push_str(&draft(init.len()+20,|dst|web_resource_slot(id.try_into().unwrap(),init.as_bytes(),dst).unwrap())?);''')
    body=patch(body,'    let template =\n        crate::routes::select_template(RUNTIME,','    let template = request_mount(','''
    let template=draft(RUNTIME.len(),|dst|web_resource_template(turned as u8,sources::can_reask(plan) as u8,dst).unwrap())?;
''')
    for name in ['link_color','live','independent_turns','ordinary_live','independent_live','has_live_style','transactional_fact']:
        start=body.index('fn '+name+'(')
        start=body.rfind('\n',0,start)+1
        body=body[:start]+body[body.index('\n}',start)+2:]
    start=body.index("pub(crate) fn slots<'a>")
    body=body[:start]+body[body.index('\n}',start)+2:]
    from script import install
    body=install(body,patch)
    import views
    body=views.install(body,patch)
    import decisions
    body=views.order(decisions.install(body,patch),patch)
    import fragments
    body=fragments.install(body,(original/'resource.rs').read_text())
    (src/'resource.rs').write_text(body+'\n'+(here/'resource.rs').read_text()+'\n'+(here/'live.rs').read_text())
    subprocess.run(['rustfmt','--edition','2021','--config','skip_children=true',src/'resource.rs'],check=True)
    subprocess.run(['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','resources_abi',
                    '-L','native='+str(work),'-l','static=resources',work/'webresources.rs','-o',work/'libresources_abi.rlib'],check=True)

def integrate():
    prepare()
    results={}
    fixture_env={}
    for name in ('LATE_RESOURCE','RESOURCE_REUSE'):
        target=work/name
        target.mkdir(exist_ok=True)
        fixture_env['EXACT_'+name+'_DIR']=str(target)
        fixture_env['EXACT_'+name+'_ORIGIN']='http://127.0.0.1:8080'
    def suite(label,package,*args):
        command=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args]
        print(' '.join(command),flush=True)
        log=work/(label+'.log')
        trace=work/(label+'.calls')
        trace.write_text('')
        with log.open('w') as out:
            p=subprocess.run(command,cwd=tree,env=dict(os.environ,WEB_RESOURCES=str(work),RUST_TEST_THREADS='2',RESOURCE_TRACE=str(trace),**fixture_env),
                             stdout=out,stderr=subprocess.STDOUT)
        data=log.read_text()
        totals=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',data,re.M)
        results[label]=dict(exit=p.returncode,counts=[sum(map(int,x)) for x in zip(*totals)],command=command)
        results[label]['compiler_pin']=os.environ['K_PIN']
        if label in ('focused','fixtures'):
            names=set(re.findall(r'^test (.+?) \.\.\. (?:ok|FAILED)$',data,re.M))
            called=set(trace.read_text().splitlines())
            results[label]['observed']=sorted(names & called)
            results[label]['unobserved']=sorted(names - called)
        if p.returncode:
            print(data[-2400:],flush=True)
            results[label]['tail']=data[-3000:].replace(str(work),'$TMPDIR').replace(str(rust),'$RUST_TREE').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(os.path.expanduser('~'),'$HOME')
        P('integration.json').write_text(json.dumps(results,indent=2)+'\n')
        return 'could not compile' not in data
    package='exact-static-web'
    if not suite('seams',package,'--lib','--','web_resource_seams'):
        raise SystemExit('fix resource seam compilation')
    if not suite('focused',package,'--lib','--','--include-ignored','resource::resource_tests::'):
        raise SystemExit('fix adapter before continuing')
    suite('fixtures',package,'--test','bar','--test','feed','--test','source_state','--test','resource_reuse','--','--include-ignored')
    suite('exact-web-routes-check','exact-web-routes-check')
    suite(package,package)
    import sys
    sys.path.insert(0,str(here.parent))
    from failures import collect
    collect(results)
    assert all(not r['exit'] and r['counts'] and r['counts'][0] for r in results.values())

if __name__=='__main__': integrate()
