"""Harvest admit and enabled on real nodes and run the linked adapter."""
import json, os
from collections import Counter
from pathlib import Path

def harvest(run,work,tree):
    from adapter.prepare import library
    library(work)
    src=(tree/'web/src/reach.rs').read_text()
    ref=work/'admit_ref.rs'
    ref.write_text(src[src.index('use exact_kernel'):src.index('const RUNTIME')]+
                   src[src.index('pub(crate) fn enabled'):src.index('pub(crate) fn runtime')])
    args=['cargo','build','--offline','--locked','--manifest-path',tree/'Cargo.toml',
          '-p','exact-plan','-p','exact-kernel-style','--message-format=json']
    paths=set()
    deps={'windows_k':work/'libwindows_k.rlib'}
    for item in map(json.loads,run(*args).splitlines()):
        for f in item.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):
                paths.add(Path(f).parent)
                name=item['target']['name']
                if name in ('exact_plan','exact_kernel_style'): deps[name]=f
    exe=work/'admit'
    trace=work/'admit.trace'
    trace.write_text('')
    run('rustc','--edition=2021','-O','oracle/admission.rs','-L',work,
        *['-Ldependency='+str(d) for d in sorted(paths)],
        *['--extern='+n+'='+str(p) for n,p in deps.items()],'-o',exe,env=dict(os.environ,ADMIT_REF=str(ref)))
    archive=run(exe,env=dict(os.environ,WINDOWS_TRACE=str(trace)))
    calls=Counter(row.split('\t')[-1] for row in trace.read_text().splitlines())
    return archive,dict(calls)

def replay(stage):
    from replay import literal
    tests=[]
    rows=Path('oracle/admission.tsv').read_text().splitlines()
    for i,line in enumerate(rows):
        kind,events,words,enabled,error=line.split('\t')
        if error=="Ok(())": error=""
        ids=json.loads(words)
        ev=literal(bytes(json.loads(events)).hex())
        n=len(error)
        test=f'''pub fn test_web_windows_admit_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8, {max(1,n)}]=fixed_new()
	var bindings: FixedArray[u32, {max(1,len(ids))}]=fixed_new()
'''
        for j,v in enumerate(ids): test+=f'\tbindings[{j}]={v}\n'
        test+=f'''	let row=bindings.as_slice().take({len(ids)})
	if web_reach_enabled(bindings: row)!={enabled}: return false
	let size=web_reach_admit(kind: {kind}, events: {ev}, bindings: row, edit dst: dst.as_mut_slice())
	if size!={n} or not dst.as_slice().eq_at(0,b"{error}"): return false
'''
        if n: test+=f'\tif web_reach_admit(kind: {kind}, events: {ev}, bindings: row, edit dst: dst.as_mut_slice().tail_mut(1))!= -1: return false\n'
        tests.append(test+'\treturn true\n')
    stage['admission']=len(rows)
    return ''.join(tests)
