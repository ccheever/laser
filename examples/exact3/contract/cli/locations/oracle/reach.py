"""Run the original cases separately, with the same generated native bindings."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

root=Path.cwd()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'locations'
tree=work/'tree'
cwd=tree/'contract/cli'
fixtures=work.parent.parent/'contract-fixtures'
env=dict(os.environ,TMPDIR=str(fixtures))
trace=work/'reach'
trace.mkdir(exist_ok=True)
info_path=Path(os.environ.get('LOC_EVIDENCE','evidence.json'))
info=json.loads(info_path.read_text())
log=(work/'adapted.log').read_text()
def runner(label):
    match=re.search(r'Running '+re.escape(label)+r' \(([^)]+)\)',log)
    assert match,label
    return tree/match[1]
unit=runner('unittests src/lib.rs')
integration=runner('tests/it/main.rs')
behavior=runner('tests/behavior.rs')
def cases(exe):
    output=subprocess.check_output([exe,'--list'],text=True,cwd=cwd,env=env)
    return re.findall(r'^(\S+): test$',output,re.M)
stock={unit:work/'stock-unit',integration:work/'stock-integration',behavior:work/'stock-behavior',
       work/'corpus-adapted':work/'corpus-stock'}

def returned(called):
    return {f for f in called if f.startswith('cli_') and 'return-'+f in called}

def check(exe,name,skip='',fault='',substitute=''):
    with tempfile.TemporaryDirectory(dir=trace) as tmp:
        probe=name.startswith('corpus::')
        args=[exe,name[8:]] if probe else [exe,'--test-threads=1','--exact',name]
        proc=subprocess.run(args,cwd=tree if probe else cwd,
                            stdout=subprocess.DEVNULL if probe else subprocess.PIPE,stderr=subprocess.PIPE,
                            env=dict(env,LOC_TRACE=tmp,LOC_SKIP=skip,LOC_DIAGNOSTIC=fault,
                                     LOC_STOCK_ENTRY=substitute,LOC_STOCK_BIN=str(stock[exe])))
        called={f.name for f in Path(tmp).iterdir()}
        if substitute:
            # Substituting the stock witness after K ran still passes the
            # functional test. It must fail the normal return-trace gate.
            assert not proc.returncode and (probe or b'1 passed; 0 failed' in proc.stdout),(name,substitute,proc.stderr[-500:])
            assert substitute in called and substitute not in returned(called),(name,substitute)
        elif fault:
            assert 'cli_loc_errors' in called and proc.returncode and b'1 failed' in proc.stdout
            if fault=='changed-id': assert b'bake-zero-size-changed' in proc.stdout
        elif skip:
            assert ('skip-'+skip in called and skip not in called and proc.returncode), (name,skip,proc.stderr[-500:])
        else:
            assert not proc.returncode and (probe or b'1 passed; 0 failed' in proc.stdout),(name,proc.stderr[-500:])
            assert returned(called)=={f for f in called if f.startswith('cli_')},(name,called)
        return sorted(returned(called))
# Bind these traces to the reviewed facade too. A later edit that keeps
# the ABI call yet discards its output must invalidate the recorded proof.
hashes={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
        for p in sorted(Path('oracle/adapter').iterdir()) if p.suffix in ('.rs','.py')}
assert hashes==json.loads(Path('oracle/adapter.sha256.json').read_text()),'adapter changed, recheck every returned value'
observations={}
commands={}
required=info['required_cases']
for name in required:
    exe=unit if name.startswith('map::') else integration
    observations[name]=check(exe,name)
    commands[name]=exe
for name in cases(behavior):
    if name.startswith('conditional_attribute_selection::'):
        observations[name]=check(behavior,name)
        commands[name]=behavior

for file in ('hello','notes','forma-starter','duo-lab'):
    probe='corpus::apps/'+file+'/app.contract'
    commands[probe]=work/'corpus-adapted'
    observations[probe]=check(commands[probe],probe)

commands['corpus::conditional']=work/'corpus-adapted'
observations['corpus::conditional']=check(work/'corpus-adapted','corpus::conditional')
def needed(name):
    if name=='corpus::apps/hello/app.contract':
        return {'cli_loc_graph','cli_loc_create','cli_loc_publication','cli_loc_context','cli_loc_sources','cli_loc_relocate'}
    if name=='corpus::conditional':return {'cli_token_links','cli_loc_selections'}
    if name.startswith('source_locations::'):return set()
    if name.startswith('map::'):
        if name.endswith('portable_paths_refuse_absolute_parent_and_platform_paths'):
            return {'cli_public_path'}
        return {'cli_loc_table'}
    if name.startswith('source_map::'):
        if 'measured_bake_refusal' in name:return {'cli_loc_bake','cli_loc_related_note','cli_loc_errors'}
        if 'development_compile_inside' in name:return {'cli_source_map_caller_record_count'}
        if 'compiled_instances_keep' in name:return {'cli_loc_table'}
        return {'cli_source_map_json'}
    return set()
missing={name:sorted(needed(name)-set(calls)) for name,calls in observations.items() if not needed(name)<=set(calls)}
print('Missing calls',missing,flush=True)
counts={module:sum(bool(calls) for name,calls in observations.items() if name.startswith(module+'::')) for module in ('map','source_map','source_locations')}
print('Cases entering K',counts,flush=True)
declared=set(Path('oracle/entries.txt').read_text().split())
entries=set()
for file in ('map','component_costs','style_sites','selection_sites','omitted_sites'):
    entries.update(re.findall(r'\bcli_k::(cli_\w+)\s*\(',(cwd/'src'/(file+'.rs')).read_text()))
assert entries==declared,entries^declared
witnesses={}
for name in sorted(observations,key=lambda s:('portable_every' in s,s.startswith('conditional'),s)):
    for function in observations[name]:
        witnesses.setdefault(function,name)
additional=entries-set(witnesses)
print('Additional probes needed',sorted(additional),flush=True)
negative={}
for function in sorted(entries & set(witnesses)):
    name=witnesses[function]
    check(commands[name],name,function)
    check(commands[name],name,substitute=function)
    negative[function]=name
bake=next(n for n in required if 'measured_bake_refusal' in n)
faults=['omitted','changed-id']
for fault in faults: check(integration,bake,fault=fault)
summary=dict(diagnostic_faults=faults,command='python3 oracle/reach.py',calls=observations,missing=missing,counts=counts,
             entries=len(entries),seeded_skips=negative,post_call_stock_refused=len(negative),
             adapter_hashes=hashes,untested=sorted(additional))
info['reach']=summary
info_path.write_text(json.dumps(info,indent=2)+'\n')
print('Skipped K entries refused',len(negative),flush=True)
if missing or additional: raise SystemExit(1)
