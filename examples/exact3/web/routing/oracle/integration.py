from pathlib import Path
import os, platform, re, shutil, subprocess, shlex
from collections import Counter

def replace_function(body,name,replacement=''):
    m=re.search(r'(?m)^(?:pub\(crate\) )?fn '+name+r'\b',body)
    assert m,name
    end=body.index('\n}',m.start())+2
    return body[:m.start()]+replacement+body[end:]

def prepare(w,rust,run):
    tree=w/'linked'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    out=tree/'web/src'
    src=rust/'web/src'
    lib=(src/'lib.rs').read_text().replace('mod activation_cache;', 'extern crate routing_abi;\nmod activation_cache;')
    (out/'lib.rs').write_text(lib)
    build=(rust/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("WEB_ROUTING_DIR"));
    println!("cargo:rerun-if-changed={}/librouting_abi.rlib", env!("WEB_ROUTING_DIR"));''')
    (tree/'web/build.rs').write_text(build)
    for file,functions in [('routes',['select_template','checked_route_hooks']),
        ('route_requests',['attach_launch','startup_activation','wire_transport','launch_template','transport_with_headers','startup_carrier'])]:
        body=(src/(file+'.rs')).read_text()
        body=body.replace('#[allow(clippy::too_many_arguments)]\n','')
        for name in functions:
            body=replace_function(body,name)
        body=body.replace('(self.startup || self.keyed) && !self.mutations','k::web_routing_decode(flags(self)).unwrap()==1')
        a='requests' if file=='route_requests' else 'routes'
        body+='\nuse crate::routing_abi as k;\n'+Path('oracle/adapter',a+'.rs').read_text()
        (out/(file+'.rs')).write_text(body)
    run('rustc','--edition=2021','--crate-name','routing_abi','--crate-type=rlib','-O',
        'oracle/adapter/lib.rs','-L',w,'-lstatic=webrouting','-o',w/'librouting_abi.rlib',
        env=dict(os.environ,BINDINGS=str(w/'webrouting.rs')))
    return tree

def integrate(w,rust,run,stage,clean,full):
    tree=prepare(w,rust,run)
    trace=w/'trace.tsv'
    trace.write_text('')
    env=dict(os.environ,WEB_ROUTING_DIR=str(w),WEB_ROUTING_TRACE=str(trace),
             CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(w/'linked-target'),RUST_TEST_THREADS='2')
    base=['cargo','test','--offline','--locked','--no-fail-fast','-p']
    if platform.system()=='Darwin':
        base=['sandbox-exec','-p','(version 1)(allow default)(deny network*)']+base
    cmds=[('routing',['exact-static-web','--lib','--','routes::','route_tests::']),
          ('requests',['exact-static-web','--test','route_requests','--test','routed_items','--','--include-ignored']),
          ('cold',['exact-static-web','--lib','--','--ignored','cold_transport_selection']),
          ('dependent',['exact-web-routes-check'])]
    if full:
        cmds.append(('web',['exact-static-web']))
    bad=[]
    for key,args in cmds:
        cmd=base+args
        print('running',key,flush=True)
        stage['commands'].append(' '.join(cmd))
        trace.write_text('')
        log=w/(key+'.log')
        with log.open('w') as f:
            code=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
        text=log.read_text()
        counts=Counter()
        for part in re.split(r'(?m)^ +(?:Running .*\.rs \(|Doc-tests )',text):
            m=re.findall(r'(?m)^test result: [A-Zok]+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
            if m: counts.update(dict(zip(['passed','failed','ignored'],map(int,m[-1]))))
        calls=Counter()
        for line in trace.read_text().splitlines():
            calls[line.split('\t')[-2]]+=1
        stage[key]=dict(counts,exit=code,calls=dict(calls))
        print(key,stage[key],flush=True)
        if code or not counts['passed'] or not calls:
            bad.append(key)
            d=Path('oracle/failures')
            d.mkdir(exist_ok=True)
            detail=re.sub(r'(?m)^test .*? \.\.\. (ok|ignored.*)\n','',text)
            (d/(key+'.txt')).write_text(clean(detail))
            if not counts: break
    stage['complete']=full and not bad
    if bad: raise RuntimeError('failed integration: '+str(bad))
