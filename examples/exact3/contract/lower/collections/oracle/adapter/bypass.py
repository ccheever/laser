"""Insert an early return at each Rust-to-K entry and require the gate to notice."""
from pathlib import Path
import os, re, subprocess

here=Path(__file__).resolve().parent

def entries():
    names=(here/"entries.txt").read_text().splitlines()
    assert names==discover(), "binding list drift"
    return names

def discover():
    import frontend
    return sorted(set(re.findall(r'(?:cl_ffi|k)::(cl_\w+)', '\n'.join(
        (here/name).read_text() for name in (
            'edges.rs','session.rs','document.rs','loans.rs','services.py','bodies.rs','origin.rs','port.rs','work.rs','flow.rs','install.py','inset.inc','template.inc','check.inc','theme.rs','nested.inc'))))) + frontend.entries()

def instrument(path, names=None, prefix='laser_'):
    code=path.read_text().replace('pub mod ffi {','pub mod ffi {\n'+(here/'observe.rs').read_text())
    for name in (entries() if names is None else names):
        start=code.index('pub fn '+name+'(')
        end=code.index('\n}',start)
        body=code[start:end]
        assert 'Ok(out_ret)' in body and (prefix+name+'(') in body
        body=body.replace('    let st = unsafe',f'    if cl_skip("{name}") {{return Ok(Default::default())}}\n    let st = unsafe')
        body=body.replace('    Ok(out_ret)',f'    if cl_replace("{name}") {{return Ok(Default::default())}}\n    cl_observe("{name}",false);\n    Ok(out_ret)')
        assert 'cl_skip(' in body
        code=code[:start]+body+code[end:]
    path.write_text(code)

def traces(path):
    if not path.exists(): return []
    return [s.split('\t') for s in path.read_text().splitlines()]

def verify(work,replace=False):
    import providers
    targets=entries()+providers.entries()
    if replace:
        targets=[name for name in targets if name=='cl_col_report' or name.startswith('cl_col_job_')]
        assert targets
    folder=work/('replace' if replace else 'skip')
    folder.mkdir(exist_ok=True)
    observed=traces(work/'contract-lower.abi')
    # Prefer a case with an observable non-default outcome. For the other
    # entries use the shortest available ordinary case in the current run.
    chosen=dict(line.split('\t') for line in (here/'witness.tsv').read_text().splitlines())
    def key(row):
        binary,test,name,_=row
        return (test!=chosen.get(name),'::abi_edges::' in test,'origin::work' in test,len(test),test)
    groups={}
    for binary,test,name,skip in sorted(observed,key=key):
        assert skip=='0'
        if test not in ('-','main'):
            groups.setdefault(name,(binary,test))
    missing=set(targets)-groups.keys()
    if missing: raise RuntimeError(f'unexercised adapter entries: {sorted(missing)}')
    results={}
    for name in targets:
        binary,test=groups[name]
        trace=folder/(name+'.trace')
        trace.unlink(missing_ok=True)
        cmd=[binary,'--exact',test,'--test-threads=1']
        env=dict(os.environ,CL_ABI_TRACE=str(trace))
        env['CL_ABI_REPLACE' if replace else 'CL_ABI_SKIP']=name
        run=subprocess.run(cmd,cwd=work/'exact3/contract/lower',stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,text=True,env=env,timeout=90)
        (folder/(name+'.log')).write_text(run.stdout)
        statuses=[s for _,case,op,s in traces(trace) if op==name and case==test]
        if statuses!=['1']: raise RuntimeError(f'no verified bypass of {name} via {test}: {statuses}')
        if run.returncode==0 or 'FAILED' not in run.stdout:
            raise RuntimeError(f'{test} did not reject skipping {name}: {run.stdout[-500:]}')
        results[name]=[test,'test failure']
    return results
