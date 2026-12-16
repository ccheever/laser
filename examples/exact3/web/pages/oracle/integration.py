"""Make disposable observation and adapter builds. Never edit the supplied tree."""
from pathlib import Path
import collections, json, os, re, shutil, subprocess

env=os.environ
root=Path(env['RUST_TREE']).resolve()
work=Path(env['TMPDIR']).resolve()
tree=work/'workspace'
src=tree/'web/src'
suites=['headings','pages','root-route','root-static','static_data_pages']
targets=[arg for s in suites for arg in ['--test',s]]
cargo=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web']

def source(name):
    return (root/'web/src'/(name+'.rs')).read_text()

def copy_tree():
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','node_modules'))
    (tree/'target').mkdir(exist_ok=True)

def observe():
    shutil.copyfile('oracle/observe.rs',src/'pages_observe.rs')
    (src/'lib.rs').write_text(source('lib')+'\nmod pages_observe;\n')
    def hook(s,name,log):
        start=s.index('fn '+name+'(')
        body=s.index('{',start)+1
        end=s.index('\n}',body)
        return s[:body]+'''
    #[allow(unused_imports)] use crate::pages_observe::{record,hex};
    '''+('let located=location.is_some();' if name=='check_expr_reason' else '')+'''
    let result=(|| {'''+s[body:end]+'''
    })();
    '''+log+'''
    result'''+s[end:]
    packing=Path('oracle/adapter/native_route.rs').read_text()
    packing=packing[packing.index('    let mut headers ='):packing.index('    let result =')]
    modules={
      'head':{
        'helper':'''let title=crate::resource::quote(&census.title);
        record(format!("helper {} {} {} {} {}",enabled(plan),census.fragment.is_some(),
            crate::routes::split::selected(plan),hex(&title),hex(&result)));''',
        'parse_closure_limit':'''let n=value.and_then(|v|v.as_u64());
        let code=match &result {Ok(n)=>*n as i32,Err(e) if e.contains("positive")=>-1,Err(_)=>-2};
        record(format!("limit {} {} {} {code}",value.is_some(),n.is_some(),n.unwrap_or(0)));''',
        'enabled':'''let kinds:String=plan.nodes.iter().map(|n|format!("{:02x}",n.node_type)).collect();
        record(format!("enabled {kinds} {} {result}",exact_kernel_style::NodeType::Head as u8));'''},
      'native_route':{
        'check_expr_reason':packing+Path('oracle/reasons.rs').read_text(),
        'authored_name':'''record(format!("name {} {}",hex(name),String::len(&result)));''',
        'candidate_route':'''let selected=plan.route_pattern(url).or_else(||plan.route_index().fallback());
        if let Some(i)=selected {
            let r=&plan.routes[i];
            record(format!("candidate true {} {} {} {} {}",plan.router.is_some(),
                r.render==RenderPolicy::Build,hex(plan.str(r.pattern)),hex(plan.str(r.pages)),result.is_some()));
        }'''},
      'static_pages':{
        'is_static_pages_route':'''record(format!("static {} {} {}",route.render==RenderPolicy::Build,hex(plan.str(route.pages)),result));''',
        'parse_exact_paths':'''let h=manifest.get("web_host");
        let code=match &result {Ok(v)=>i32::from(*v),Err(_)=>-3};
        record(format!("host {} {} {code}",h.is_some(),hex(h.and_then(|v|v.as_str()).unwrap_or_default())));''',
        'expand_route_documents':'''if let Ok(rows)=&result { for (u,f) in rows {record(format!("file {} {}",hex(u),hex(f)));} }''',
        'literal_escape_redirect_row':'''record(format!("redirect {} {}",hex(pattern),hex(result["pattern"].as_str().unwrap())));'''}
    }
    for name,entries in modules.items():
        s=source(name)
        for fn,log in entries.items():
            s=hook(s,fn,log)
        (src/(name+'.rs')).write_text(s)

def suite(label,args,observe=False,extra=(),fault='',workspace=tree):
    log=work/(label+'.log')
    trace=work/(label+'.trace')
    trace.write_text('')
    helper=work/(label+'.helpers')
    helper.write_text('')
    key='PAGES_CAPTURE' if observe else 'PAGES_HITS'
    print('running',label,*args,flush=True)
    command=args+['--','--test-threads=2',*extra]
    with log.open('w') as out:
        rc=subprocess.run(command,cwd=workspace,
            env=dict(env,PAGES_BYPASS=fault,PAGES_HELPERS=str(helper),**{key:str(trace)}),stdout=out,stderr=subprocess.STDOUT).returncode
    s=log.read_text()
    rows=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',s)
    results={k:sum(int(row[i]) for row in rows) for i,k in enumerate(['passed','failed','ignored'])}
    calls=collections.Counter()
    for line in trace.read_text().splitlines():
        thread,_,call=line.partition('\t')
        calls[thread]+=1
    tests=re.findall(r'^test (\S+) \.\.\. ok$',s,re.M)
    results.update(exit=rc,commands=[' '.join(command)],
        traced_tests=sorted(set(tests).intersection(calls)),calls=sum(calls.values()))
    results['failures']=re.findall(r'^test (\S+) \.\.\. FAILED$',s,re.M)
    if fault:
        results['commands'][0]='PAGES_BYPASS='+fault+' '+results['commands'][0]
        assert 'seeded bypass '+fault in s,label
        if fault!='web_head_emit':
            assert rc and results['failed'],label
    elif rc: print(s[-800:],flush=True)
    print(label,results['passed'],results['failed'],results['ignored'],results['calls'],flush=True)
    return results

def capture():
    observe()
    result=suite('capture',cargo+targets,True)
    if not result["passed"]: return result
    lines=sorted(set(s.split('\t',1)[1] for s in (work/'capture.trace').read_text().splitlines()))
    (work/'observed.tsv').write_text('\n'.join(l+'-' if l.endswith(' ') else l for l in lines)+'\n')
    return result

if __name__=='__main__':
    copy_tree()
    print(capture())

def full(label,package):
    import sys, shlex
    cmd=cargo[:-1]+[package]
    if sys.platform=='darwin':
        cmd=['sandbox-exec','-p','(version 1)(allow default)(deny network*)']+cmd
    elif sys.platform.startswith('linux'):
        cmd=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())]+cmd
    log=work/(label+'.log')
    trace=work/(label+'.trace')
    trace.write_text('')
    options=dict(env,RUST_TEST_THREADS='2',PAGES_HITS=str(trace),CARGO_NET_OFFLINE='true',
        NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    (tree/'target').mkdir(exist_ok=True)
    print('running',label,flush=True)
    with log.open('w') as out:
        rc=subprocess.run(cmd,cwd=tree,env=options,stdout=out,stderr=subprocess.STDOUT).returncode
    summary=summarize(label,rc,shlex.join(cmd))
    print(label,summary,flush=True)
    (work/(label+'.json')).write_text(json.dumps(summary))
    return summary


def summarize(label,rc,command):
    out=(work/(label+'.log')).read_text()
    trace=work/(label+'.trace')
    sections=re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',out)[1:]
    totals=collections.Counter()
    failed=[]
    for group in sections:
        stats=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',group)
        if stats:
            totals.update(dict(zip(['passed','failed','ignored'],map(int,stats[-1]))))
            # Nested test processes can also print a FAILED banner. Only
            # the final parent failure list belongs to this target.
            if int(stats[-1][1]):
                block=group.rsplit('test result:',1)[0].rsplit('\nfailures:\n',1)[-1]
                names=re.findall(r'(?m)^    (\S+)$',block)
                assert len(names)==int(stats[-1][1]),(group[:90],names)
                failed.extend(names)
    return dict(totals,exit=rc,command=command,traced_entries=len(trace.read_text().splitlines()),
                failures=sorted(failed))
