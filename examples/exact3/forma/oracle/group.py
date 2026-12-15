"""One group owns its vectors, adapters and coverage. Share build mechanics."""
import faults
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys
import os
import aggregate as a
import check as c
from production import blob
from design import chunks

name=sys.argv[1]
group=Path(name)
local=group/'oracle'
c.work=c.target_dir/('forma-group-'+name)
c.abi=c.work/'abi'
c.abi.mkdir(exist_ok=True,parents=True)
report=c.report
report['group']=name
groups=a.manifest()
selected=groups[:groups.index(name)+1]
files=[]
adapters=[]
for parent in selected[1:]:
    path=Path(parent)
    files.extend(a.sources(parent))
    module=path/'oracle/prepare.py'
    if module.exists():
        spec=importlib.util.spec_from_file_location(parent+'_setup',module)
        setup=importlib.util.module_from_spec(spec)
        spec.loader.exec_module(setup)
        if hasattr(setup,'bypass'):
            adapters.append((path,setup.bypass))
        if parent==name:
            own=setup

def replay():
    checks=(local/'replay.lsrk').read_text()
    if (local/'boundaries.lsrk').exists():
        checks+='\n'+(local/'boundaries.lsrk').read_text()
    return checks+chunks((local/(name+'.txt')).read_text(),name,'forma_'+name+'_replay',blob)

def audit_library(tests):
    # Keep every function of the group under test, every declaration
    # except unused lower-level functions, and all replay helpers. The
    # three-arm checks, seeded faults, ABI and Wasm still use the full join.
    if not (local/'audit-closure').exists():
        return body
    functions=faults.functions(body)
    names=set(functions)
    refs=re.compile(r'\b(\w+)\s*\(')
    roots=tests+'\n'.join(p.read_text() for p in a.sources(name))
    keep=set(refs.findall(roots)) & names
    todo=list(keep)
    while todo:
        fn=todo.pop()
        more=(set(refs.findall(functions[fn])) & names)-keep
        keep.update(more)
        todo.extend(more)
    pattern=re.compile(r'(?m)^(?:@export_abi\n)?'+faults.FUNCTION.pattern.removeprefix('(?m)'))
    result=pattern.sub(lambda m:m[0] if m[1] in keep else '',body)
    assert set(faults.functions(result))==keep
    return result

def mutate():
    tests=replay()
    calls=re.findall(r'^pub fn (test_\w+)\(',tests,re.M)
    assert calls
    entry="pub fn main() -> u32:\n"+''.join(f"\tif not {call}(): return {i+1}\n" for i,call in enumerate(calls))+"\treturn 0\n"
    program=audit_library(tests)+tests+entry
    if sys.argv[2:]==['probe-source']:
        sys.stdout.write(program)
        return
    dest=Path(os.environ.get('KMUTATE_ROOT',os.environ['TMPDIR']))/(name+'_probe.lsrk')
    dest.write_text(program)
    r=subprocess.run([c.laser,'run',dest,'--entry','main','--release'],stdout=subprocess.PIPE,text=True)
    sys.exit(0 if r.returncode==0 and r.stdout.strip()=='0' else 1)

def example(stock):
    import shutil
    src=stock/'forma/src'
    dst=stock/'forma/examples'/name
    (dst.parent/(name+'.rs')).unlink(missing_ok=True)
    if dst.exists(): shutil.rmtree(dst)
    shutil.copytree(src,dst)
    parts=[local/(part+'.rs') for part in (local/'HARVEST').read_text().split()]
    example=(src/'lib.rs').read_text()+'\nmod samples {\n'+'\n'.join(p.read_text() for p in parts)+'\n}\nfn main(){samples::harvest()}\n'
    if hasattr(own, 'instrument'):
        example=own.instrument(c,dst,example)
    c.write(dst/'main.rs',example)

def run():
    for source,sha in c.identity['source_sha256'].items():
        assert hashlib.sha256((c.rust/source).read_bytes()).hexdigest()==sha,source
    c.build(body)
    c.stage=report['rung2']
    stock=c.workspace('stock')
    c.private_inputs(stock)
    own.prepare(c,stock)
    example(stock)
    raw=c.cargo(stock,'run','-p','exact-forma','--example',name)
    assert raw and raw==(local/(name+'.txt')).read_text(),'oracle drift'
    c.stage['vectors']={name:len(raw.splitlines())}
    tests=replay()
    program=c.work/'replay.lsrk'
    c.write(program,body+tests)
    result=json.loads(c.run(c.laser,'test',program,'--json'))
    assert result['ok'] and result['arms']==c.arms and result['passed']>0
    c.stage.update(arms=c.arms,passed=result['passed'],refused=[])
    if (local/'mutation-audit.tsv').exists():
        c.stage['recorded_independent_audit']=json.loads(c.run(sys.executable,'oracle/group_audit.py',name,'recorded'))
    faults.run(c,group,body,tests,result['passed'])
    c.stage=report['wasm32']
    c.wasm(opt_size='folding' in selected)
    c.stage=report['rung3']
    c.integrate(stock,adapters)
    if hasattr(own, 'stress'):
        own.stress(c,stock)
    assert c.compiler_pin()==report['compiler_pin'] and c.tools()==report['tool_sha256']

if sys.argv[2:]==['harvest']:
    stock=c.work/'stock'
    if not (stock/'forma/src').exists(): stock=c.workspace('stock')
    c.private_inputs(stock)
    own.prepare(c,stock)
    example(stock)
    raw=c.cargo(stock,'run','-p','exact-forma','--example',name)
    assert raw
    c.write(local/(name+'.txt'),raw)
    print(len(raw.splitlines()),'rows')
    sys.exit(0)
body=a.assembly(files)
if sys.argv[2:] in (['mutate'],['probe-source']):
    mutate()
    sys.exit(0)
assert not sys.argv[2:]
try:
    run()
except Exception as e:
    report['failures'].append(str(e))
    raise
finally:
    c.write(group/'evidence.json',json.dumps(report,indent=2)+'\n')
