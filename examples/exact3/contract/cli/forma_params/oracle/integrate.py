"""Run both complete suites and measure which selected tests enter K."""
from pathlib import Path
import csv, json, os, re, runpy, subprocess, sys

here=Path.cwd()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'fp'
tree=work/'tree'
rust=Path(os.environ['RUST_TREE']).resolve()
shared=here.parent/'oracle/adapter'
env=os.environ.copy()
tmp=work.parent.parent/'fp-fixtures'
tmp.mkdir(exist_ok=True)
env.update(TMPDIR=str(tmp),CARGO_TARGET_DIR=str(tree/'target'),CARGO_PROFILE_TEST_DEBUG='0',CLI_WORK=str(work))
cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
recover=runpy.run_path(str(here.parent/'locations/oracle/recover.py'))['recover']
expected=[]
for r in csv.DictReader(open('coverage.csv')):
    if r['kind']=='test':
        p=rust/r['rust_path']
        expected.extend(p.stem+'::'+t for t in re.findall(r'#\[test\]\s*fn (\w+)\(',p.read_text()))
assert len(expected)==73

def summary(stage,text,code,recovered):
    sections=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',text,maxsplit=1,flags=re.M)
    assert len(sections)==2, text[-1000:]
    sections[0]+='\n'+recovered
    result=dict(stage=stage,command=' '.join(cmd),exit=code)
    for name,s in zip(('contract','exact-agent-mcp'),sections):
        counts={k:len(re.findall(r'^test \S+(?: - should panic)? \.\.\. '+w,s,re.M))
                 for k,w in [('passed','ok'),('failed','FAILED'),('ignored','ignored')]}
        result[name]=counts
    s='\n'.join(sections)
    seen=set(re.findall(r'^test (\S+) \.\.\. ok$',s,re.M))
    result.update(missing=sorted(set(expected)-seen),assigned_passed=len(set(expected)&seen),
                  failures=sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',s,re.M)),
                  aborted=re.findall(r'^ABORT .*$',s,re.M),
                  recovered=len(re.findall(r'^test .+ \.\.\. ',recovered,re.M)))
    result['output']=[x for x in s.splitlines() if 'overflowed its stack' in x or 'fatal runtime error' in x or x.startswith('error: ')][:15]
    print(stage, result['contract'],result['exact-agent-mcp'],result['aborted'],flush=True)
    return result

def suite(stage):
    log=work/(stage+'.log')
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text()
    (work/(stage+'.status')).write_text(str(p.returncode))
    recovered=recover(text,tree,env,work/(stage+'-recovered.log'))
    return summary(stage,text,p.returncode,recovered)

def trace():
    s=(work/'adapted.log').read_text()
    exe=tree/re.search(r'Running tests/it/main.rs \(([^)]+)\)',s)[1]
    calls={}
    for name in sorted(expected):
        dest=work/'trace'
        dest.unlink(missing_ok=True)
        p=subprocess.run([exe,'--exact',name],env=dict(env,FP_TRACE=str(dest)),cwd=tree/'contract/cli',
                         text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if p.returncode or '1 passed' not in p.stdout:
            print(name,p.stdout[-500:])
            raise RuntimeError(name)
        calls[name]=sorted(set(dest.read_text().splitlines())) if dest.exists() else []
    return calls

def run():
    subprocess.run(['python3',shared/'integrate.py','stock','forma_params'],cwd=work,env=env,check=True)
    for m in ['levels','params','uses']:
        (tree/('contract/cli/src/forma_'+m+'.rs')).touch()
    (here/'oracle/integration.json').unlink(missing_ok=True)
    stock=suite('stock')
    runpy.run_path(str(here/'oracle/adapter/install.py'))['install'](work,tree,rust)
    env['RUSTC_WRAPPER']=str(shared/'compiler.py')
    env['RUSTDOCFLAGS']='-L dependency='+str(work)+' --extern cli_k='+str(work/'libcli_k.rlib')
    for r in csv.DictReader(open('coverage.csv')):
        if r['kind']=='test': assert (rust/r['rust_path']).read_bytes()==(tree/r['rust_path']).read_bytes()
    adapted=suite('adapted')
    result=dict(runs=[stock,adapted])
    a,b=[set(r['failures']+r['aborted']) for r in [stock,adapted]]
    result.update(only_stock=sorted(a-b),only_adapted=sorted(b-a))
    result['rung3']=False
    (here/'oracle/integration.json').write_text(json.dumps(result,indent=2).replace(str(work),'$WORK').replace(str(tmp),'$FIXTURES')+'\n')
    if not adapted['missing']:
        result['calls']=trace()
    result['rung3']=all(not r['exit'] and not r['missing'] and not r['aborted'] and not r['failures'] and r['exact-agent-mcp']['passed'] for r in result['runs'])
    output=json.dumps(result,indent=2).replace(str(work),'$WORK').replace(str(tmp),'$FIXTURES')
    (here/'oracle/integration.json').write_text(output+'\n')
    calls=result.get('calls',{})
    assert len(calls)==len(expected) and all(v for k,v in calls.items() if k.startswith('forma_levels::'))
    supplemental=json.loads((here/'evidence.json').read_text())['supplemental']['cases']
    for row in csv.DictReader(open('coverage.csv')):
        if row['status']!='replayed':continue
        prefix=Path(row['rust_path']).stem+'::'
        keys=[name for name in expected if name.startswith(prefix)]
        assert keys and all(calls[k] or supplemental.get(k) for k in keys),prefix
    assert set().union(*calls.values()) >= {'cli_fp_answer','cli_fp_projection','cli_params_of','cli_fold_with','cli_fp_plan_sites'}
    for key in ('contract','exact-agent-mcp'):
        assert sum(stock[key].values())+len(stock['aborted'])==sum(adapted[key].values())+len(adapted['aborted'])
    return not (b-a or stock['missing'] or adapted['missing'] or not adapted['exact-agent-mcp']['passed'] or adapted['exact-agent-mcp']['failed'])
if __name__=='__main__':
    sys.exit(0 if run() else 1)
