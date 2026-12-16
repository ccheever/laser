from pathlib import Path
import re,os,subprocess,shlex
from .install import install
from .resume import resume
from .trace import start,finish,all_entries
from collections import Counter
from hashlib import sha256

def outcomes(text):
    # Namespace repeated libtest names by Cargo target, not binary hash.
    target=''
    rows=Counter()
    for line in text.splitlines():
        if m:=re.match(r' +Running (.*?) \(',line):
            target=m[1]
        if m:=re.match(r'test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',line):
            rows[f'{target} {m[1]} {m[2]}']+=1
    return rows

def difference(before,after):
    return dict(stock_only=sorted((before-after).elements()),adapter_only=sorted((after-before).elements()))

def verify_comparison():
    a=outcomes("     Running tests/a.rs (bin)\ntest x ... ok\ntest y ... FAILED\ntest z ... ignored")
    assert len(a)==3 and not any(difference(a,a).values())
    for other in [list(a)[1:],list(a)+['new FAILED'],[v.replace(' ok',' FAILED') for v in a]]:
        assert any(difference(a,Counter(other)).values())


def suites(root,work,tree,rust,run,results,clean):
    verify_comparison()
    import edits,extra
    edits.build(root,tree,work,run,results)
    extra.build(run,results)
    observations={}
    env=os.environ
    env['CARGO_TARGET_DIR']=str(tree/'target')
    ex=tree/'contract/cli/examples'
    for file in ('harvest.rs','cases/mtime.rs','cases/plan_loan.rs','cases/surfaces.rs','cases/publication.rs','cases/reach.rs','cases/launch.rs','cases/abi.rs','cases/plans.rs','cases/tools.contract','sweep.rs'):
        (ex/file).unlink(missing_ok=True)
    cargo=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    def one(name,args):
        print(name,flush=True)
        if name!='stock_suite': trace=start(work)
        p=subprocess.run(args,cwd=tree,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        code,text=p.returncode,p.stdout
        (work/(name+'.log')).write_text(text)
        entry=dict(name=name,command=shlex.join(args),exit=code,cwd='$WORK/tree')
        results['rungs']['3'].append(entry)
        if code:
            if name not in ('stock_suite','adapter_suite'):
                results['failed_steps'].append(name)
            entry['output']=clean(text[-1100:])
            if 'test result:' not in text: raise RuntimeError(entry['output'])
        text,retries=resume(tree,work,name,text)
        if name!='stock_suite':
            # game_shortcut_warnings returns before keys() without a keys
            # file. The independent adapter observations require all eight
            # and exercise both readers against their pinned replacements.
            required=all_entries-{'keys'}
            if name!='adapter_suite': required=required-{'shape'}
            if not finish(trace,entry,required):
                results['failed_steps'].append(name+' K entry proof')
        observations[name]=outcomes(text)
        entry['outcomes_sha256']=sha256(repr(sorted(observations[name].items())).encode()).hexdigest()
        entry['aborted_tests']=sorted(r['aborted'] for r in retries if 'aborted' in r)
        if retries:
            for attempt in retries:
                if 'output' in attempt: attempt['output']=clean(attempt['output'])
            entry['remaining']=retries
        sections=re.split(r'(?m)^ +Running unittests src/lib.rs \(.*?exact[-_]agent[-_]mcp',text,maxsplit=1)
        for key,part in zip(('contract','exact-agent-mcp'),sections):
            match=re.findall(r'(?m)^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',part)
            entry[key]={k:sum(s==k for _,s in match) for k in ('ok','FAILED','ignored')}
        entry['failures']=sorted(re.findall(r'(?m)^test (\S+)(?: - should panic)? \.\.\. FAILED$',text))
        entry['aborts']=re.findall(r'(?m)^fatal runtime error: .*$',text)
        entry['assigned']=sorted(re.findall(r'(?m)^test ((?:surface::tests|publication::tests|plan_surface|launch_identity)::\S+) \.\.\. ok$',text))
        print(entry.get('contract'),entry.get('exact-agent-mcp'),len(entry['assigned']),flush=True)
        return entry
    for module in ['publication','surface','reach']:
        path='contract/cli/src/'+module+'.rs'
        assert (tree/path).read_bytes()==(rust/path).read_bytes()
        (tree/path).touch()
    stock=one('stock_suite',cargo)
    from .entries import entries
    entries(root,work,tree,run,results,False)
    install(root,work,tree,rust,run)
    focus=['cargo','test','--offline','--locked','-p','contract','--lib','--test','it','--test','preflight','--',
           '--test-threads=2','surface::tests::','publication::tests::','launch_identity::','plan_surface::','publication','shared_bundle','interrupted_']
    limited=one('assigned_and_recovery',focus)
    if len(limited['assigned'])!=6: results['failed_steps'].append('assigned tests missing')
    adapted=one('adapter_suite',cargo)
    delta=difference(observations['stock_suite'],observations['adapter_suite'])
    for field in ('exit','aborts','aborted_tests','contract','exact-agent-mcp','assigned'):
        if stock.get(field)!=adapted.get(field):
            delta[field]=[stock.get(field),adapted.get(field)]
    results['integration_delta']=delta
    if any(delta.values()): results['failed_steps'].append('stock/adapter outcomes differ')
    for entry in [stock,adapted]:
        dep=entry.get('exact-agent-mcp',{})
        if not dep.get('ok') or dep.get('FAILED'): results['failed_steps'].append('missing or failing dependent')
        if len(entry['assigned'])!=6: results['failed_steps'].append('missing assigned cases')
        if entry['exit'] and (entry['exit']!=101 or not (entry['failures'] or entry['aborted_tests'])):
            results['failed_steps'].append('unexpected Cargo exit')
    results['integration_red']=[e['name'] for e in (stock,adapted) if e['exit']]
    print('Full integration failures',results['integration_red'],'delta',delta,flush=True)
    entries(root,work,tree,run,results,True)
    from .agent import join_agent
    join_agent(root,work,tree,rust,run,os.environ['LASER'])
    joined=one('joined_faces',focus+['agent_manifest::'])
    if len(joined['assigned'])!=6 or joined['contract']['ok']<=limited['contract']['ok']:
        results['failed_steps'].append('joined face tests missing')
    results['rung3_passed']=not results['integration_red'] and not results['failed_steps']
