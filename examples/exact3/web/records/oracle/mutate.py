"""Run one seeded K change against the same committed vectors, in a fresh directory."""
import os, sys, tempfile, subprocess
from pathlib import Path
import json,laser_test
from join import join,stage
from replay import tests

files = sorted(Path.cwd().glob("*.lsrk"))
if Path.cwd()/"types.lsrk" in files: files.remove(Path.cwd()/"types.lsrk")
src = join(files) + tests(json.loads(Path('oracle/vectors.json').read_text()))
# Keep the transitive callees of this file's replay groups.
import re
which=Path(sys.argv[1]).stem
groups={
    'table':'table',
    'plan_sites':'plan',
    'fixtures':'filename inline ceiling fixture_guards',
    'build_fields':'fields receipt_raw',
    'sources':'sources',
    'carrier':'leaves',
    'effects':'effects',
    'selections':'origin site css expression bounds_selection',
    'input_error':'input_error bounds_error',
    'ranges':'binding lines bounds bad_index compiler_edge',
    'diagnostic':'diagnostic usage compiler bad_index bounds',
    'paths':'key limits',
    'names':'path consult bad_index compiler_edge',
    'build_record':'sidecar receipt missing refusal bounds fields',
    'stage':'inputs stage',
    'inputs':'inputs bad_inputs',
    'reader':'receipt why reader_guards',
    'provenance':'why reader_guards',
    'writer':'diagnostic usage compiler bounds',
}
if which=="single":
    from faults import wasm_faults,audit_faults
    before,after,group=(wasm_faults+audit_faults)[int(sys.argv[2])]
    groups[which]=group
    assert before in src
    src=src.replace(before,after,1)
if which in groups:
    declarations=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record) (\w+)', src, re.M))
    catalog={m[1]:src[m.start():declarations[i+1].start() if i+1<len(declarations) else len(src)] for i,m in enumerate(declarations)}
    pending={k for k in catalog if any(k.startswith("test_web_records_"+g) for g in groups[which].split())}
    keep=set()
    while pending:
        n=pending.pop()
        keep.add(n)
        pending|=(set(re.findall(r"\b\w+\b",catalog[n]))&catalog.keys())-keep
    imports=re.findall(r'^from "(.*?)" import (.*)$',src,re.M)
    src="\n".join(s for k,s in catalog.items() if k in keep)
    for module,names in imports:
        used=[name for name in names.split(', ') if re.search(r'\b'+name+r'\b',src)]
        if used:src=f'from "{module}" import '+', '.join(used)+'\n'+src
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    unit = Path(d)/'mutant.lsrk'
    stage(unit,src)
    if which=="all" or (which=="single" and int(sys.argv[2])>=len(wasm_faults)):
        p=subprocess.run(laser_test.command(os.environ['LASER'],unit,30000),capture_output=True,text=True,timeout=180)
        result=laser_test.report(p,unit)
        if p.returncode and result['failed']:
            print(json.dumps(result['failures'][0]),flush=True)
            sys.exit(1)
        assert result['ok']
        sys.exit(0)
    wasm = Path(d)/'mutant.wasm'
    subprocess.run([os.environ['LASER'],'build',unit,'--release','--lean','--target=wasm32','-o',wasm,'--json'], check=True, stdout=subprocess.DEVNULL)
    try:
        subprocess.run(['node','oracle/wasm.js',wasm],check=True,timeout=6)
    except subprocess.TimeoutExpired:
        with open(Path(os.environ['TMPDIR'])/'mutation-timeouts.log','a') as f: print(which,file=f)
        raise
