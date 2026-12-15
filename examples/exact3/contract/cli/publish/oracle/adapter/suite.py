from pathlib import Path
import re,os,subprocess,shlex
from .install import install

def suites(root,work,tree,rust,run,results,clean,prior=None):
    env=os.environ
    env['CARGO_TARGET_DIR']=str(tree/'target')
    ex=tree/'contract/cli/examples'
    for file in ('harvest.rs','cases/mtime.rs','cases/surfaces.rs','cases/publication.rs','cases/reach.rs','cases/launch.rs'):
        (ex/file).unlink(missing_ok=True)
    cargo=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    def one(name,args,existing=None):
        print(name,flush=True)
        if existing:
            text=Path(existing).read_text()
            code=101 if 'error: ' in text else 0
        else:
            p=subprocess.run(args,cwd=tree,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            code,text=p.returncode,p.stdout
        (work/(name+'.log')).write_text(text)
        entry=dict(name=name,command=shlex.join(args),exit=code,cwd='$WORK/tree')
        results['rungs']['3'].append(entry)
        if code:
            results['failed_steps'].append(name)
            entry['output']=clean(text[-1100:])
            if 'test result:' not in text: raise RuntimeError(entry['output'])
        sections=re.split(r'(?m)^ +Running unittests src/lib.rs \(.*?exact[-_]agent[-_]mcp',text,maxsplit=1)
        for key,part in zip(('contract','exact-agent-mcp'),sections):
            match=re.findall(r'(?m)^test (\S+) \.\.\. (ok|FAILED|ignored)',part)
            entry[key]={k:sum(s==k for _,s in match) for k in ('ok','FAILED','ignored')}
        entry['failures']=sorted(re.findall(r'(?m)^test (\S+) \.\.\. FAILED$',text))
        entry['aborts']=re.findall(r'(?m)^fatal runtime error: .*$',text)
        entry['assigned']=sorted(re.findall(r'(?m)^test ((?:surface::tests|publication::tests|plan_surface|launch_identity)::\S+) \.\.\. ok$',text))
        print(entry.get('contract'),entry.get('exact-agent-mcp'),len(entry['assigned']),flush=True)
        return entry
    stock=one('stock_suite',cargo,prior)
    install(root,work,tree,rust,run)
    focus=['cargo','test','--offline','--locked','-p','contract','--lib','--test','it','--test','preflight','--',
           '--test-threads=2','surface::tests::','publication::tests::','launch_identity::','plan_surface::','publication','shared_bundle','interrupted_']
    limited=one('assigned_and_recovery',focus)
    if len(limited['assigned'])!=6: results['failed_steps'].append('assigned tests missing')
    adapted=one('adapter_suite',cargo)
    results['integration_delta']={key:sorted(set(a['failures'])-set(b['failures'])) for key,a,b in
                                  [('stock_only',stock,adapted),('adapter_only',adapted,stock)]}
    for entry in [stock,adapted]:
        if not entry.get('exact-agent-mcp',{}).get('ok'): results['failed_steps'].append('missing dependent')
