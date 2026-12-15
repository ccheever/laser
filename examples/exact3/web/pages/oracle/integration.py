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

def observe():
    shutil.copyfile('oracle/observe.rs',src/'pages_observe.rs')
    (src/'lib.rs').write_text(source('lib')+'\nmod pages_observe;\n')
    def hook(s,name,log):
        start=s.index('fn '+name+'(')
        body=s.index('{',start)+1
        end=s.index('\n}',body)
        return s[:body]+'''
    #[allow(unused_imports)] use crate::pages_observe::{record,hex};
    let result=(|| {'''+s[body:end]+'''
    })();
    '''+log+'''
    result'''+s[end:]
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

def suite(label,args,observe=False):
    log=work/(label+'.log')
    trace=work/(label+'.trace')
    trace.write_text('')
    key='PAGES_CAPTURE' if observe else 'PAGES_HITS'
    print('running',label,*args,flush=True)
    with log.open('w') as out:
        rc=subprocess.run(args+['--','--test-threads=2'],cwd=tree,
            env=dict(env,**{key:str(trace)}),stdout=out,stderr=subprocess.STDOUT).returncode
    s=log.read_text()
    rows=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',s)
    results={k:sum(int(row[i]) for row in rows) for i,k in enumerate(['passed','failed','ignored'])}
    calls=collections.Counter()
    for line in trace.read_text().splitlines():
        thread,_,call=line.partition('\t')
        calls[thread]+=1
    tests=re.findall(r'^test (\S+) \.\.\. ok$',s,re.M)
    results.update(exit=rc,commands=[' '.join(args+['--','--test-threads=2'])],
        traced_tests=sorted(set(tests).intersection(calls)),calls=sum(calls.values()))
    if rc: print(s[-2500:],flush=True)
    print(label,results['passed'],results['failed'],results['ignored'],results['calls'],flush=True)
    return results

def capture():
    observe()
    result=suite('capture',cargo+targets,True)
    if not result["passed"]: return result
    lines=sorted(set(s.split('\t',1)[1] for s in (work/'capture.trace').read_text().splitlines()))
    (work/'observed.tsv').write_text('\n'.join(lines)+'\n')
    return result

if __name__=='__main__':
    copy_tree()
    print(capture())
