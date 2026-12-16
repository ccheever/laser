from test_report import test_file
from link import link
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

env = os.environ
scratch = Path(env['TMPDIR'])
laser = env['LASER']
source = scratch/'wgpu.lsrk'
gpu = scratch/'gpu'
root = Path.cwd()
log = []
def run(*cmd, cwd=root, expect=0):
    result = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    msg = result.stdout
    command = ' '.join(map(str,cmd)).replace(str(scratch),'$S').replace(laser,'$LASER')
    command=command.replace(str(env.get('CARGO_TARGET_DIR')),'$CARGO_TARGET_DIR')
    if 'WG_CHANGE_ANSWER' in env: command='WG_CHANGE_ANSWER='+env['WG_CHANGE_ANSWER']+' '+command
    if 'WG_BYPASS' in env: command='WG_BYPASS='+env['WG_BYPASS']+' '+command
    log.append(dict(command=command, status=result.returncode))
    (scratch/f'run{len(log)}.log').write_text(msg)
    if expect is not None and (result.returncode==0) != (expect==0):
        print(command, msg[-3000:])
        raise SystemExit(1)
    print(command, msg[-250:] if not msg.startswith('const WG_ESCAPE') else 'Unicode table verified',flush=True)
    return msg

def modules():
    shutil.copy("types.lsrk",scratch)
    shutil.copy("queue_types.lsrk",scratch)
    shutil.copy("job_types.lsrk",scratch)
    shutil.copy("canvas_types.lsrk",scratch)
    shutil.copy("window_types.lsrk",scratch)
    for name in ['number.lsrk','fields.lsrk']:
        shutil.copy(Path('vendor/base/007')/name,scratch/name)

def assemble():
    parts=[Path(f).read_text() for f in Path('order').read_text().split()]
    imports=[line for s in parts for line in s.splitlines() if line.startswith('from ')]
    return '\n'.join(imports+[re.sub('^from .*$', '', s, flags=re.M) for s in parts])

def replay(impl, lines):
    tests=[block for block in Path('oracle/private.lsrk').read_text().split('\n\n') if all(('fn '+n+'(') in impl or ('fn '+n+'(') in block for n in re.findall(r'(?<!test_)\b(wg_\w+)\(',block))]
    if 'WG_FILE' not in env:
        tests.extend(p.read_text() for p in sorted(Path('repro').glob('*.lsrk')))
    for i in range(0,len(lines),24):
        tests.append(f'pub fn test_wg_{i}() -> bool:')
        tests.extend(f'\tif not ({line}): return false' for line in lines[i:i+24])
        tests.append('\treturn true')
    f = scratch/'replay.lsrk'
    f.write_text(impl+'\n'+'\n'.join(tests)+'\n')
    return f

impl=assemble()
vectors=Path('oracle/vectors.txt')
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
if mode=='repro':
    modules()
    helpers=[s for s in Path('oracle/private.lsrk').read_text().split('\n\n') if s.startswith(('fn bytes_match(', 'fn wg_check_example('))]
    source.write_text(impl+'\n'+'\n'.join(helpers+[p.read_text() for p in sorted(Path('repro').glob('*.lsrk'))]))
    print('Reproducers passed',test_file(run,laser,source))
    sys.exit()
if 'WG_FILE' not in env:
    from snapshots import verify
    base_snapshots=verify()
if mode=='mutations': sys.exit(subprocess.call(['oracle/mutate.sh',*sys.argv[2:]]))
if mode=='replay':
    lines=vectors.read_text().splitlines()+Path('oracle/products.txt').read_text().splitlines()+Path('oracle/batches.txt').read_text().splitlines()
    if 'WG_FILE' in env:
        impl=Path(env['WG_FILE']).read_text()
        if env["WG_FILE"]=="execute.lsrk": impl+="\n"+"\n".join(Path(p).read_text() for p in ["vendor/device/types.lsrk","vendor/base/007/text.lsrk"])
        names=set(re.findall(r'pub fn (wg_\w+)',impl))
        if env['WG_FILE']=='attachments.lsrk':
            impl+='\n'+Path('vendor/base/007/text.lsrk').read_text()
            names.update(['wg_check_reason','wg_check_setup'])
        if env['WG_FILE']=='platform.lsrk':
            impl=Path('attachments.lsrk').read_text()+'\n'+Path('vendor/base/007/text.lsrk').read_text()+'\n'+impl
            names.update(['wg_check_platform','wg_check_example'])
        if env['WG_FILE']=='diagnostic.lsrk':
            impl=assemble()
            names.update(['wg_check_diagnostic','wg_check_quote'])
        if env['WG_FILE']=='submit.lsrk':
            impl=assemble()
            names=set(re.findall(r'pub fn (wg_\w+)',Path('submit.lsrk').read_text()))
        if env['WG_FILE']=='lib.lsrk': names.add('wg_cancel_trace')
        lines=[v for v in lines if v.split('(')[0] in names]
    import tempfile
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        scratch=Path(tmp)
        modules()
        print('Replay passed',test_file(run,laser,replay(impl,lines)))
    sys.exit()
modules()
source.write_text(impl)
build=run(laser,'build',source,'--release','--lean','--emit-abi',scratch/'abi','--static-lib',scratch/'libwg.a')
wasm=run(laser,'build',source,'--release','--lean','--target=wasm32','-o',scratch/'wgpu.wasm')
if mode=='build': sys.exit()
if mode not in ('record','bench','check','portable'):
    raise SystemExit('usage: check.sh [build|replay|portable|record|bench|mutations]')
tree=Path(env['RUST_TREE'])
cargo=['cargo','test','--offline','--locked','-p','exact-gpu-wgpu']
src=gpu/'wgpu/src'
def fresh():
    if gpu.exists(): shutil.rmtree(gpu)
    shutil.copytree(tree/'gpu',gpu,ignore=shutil.ignore_patterns('target','.git'))
    # A prior overlay can have a different path but an identical package
    # fingerprint. Explicitly invalidate only the two local scratch packages.
    run('cargo','clean','--offline','--locked','-p','exact-gpu-device','-p','exact-gpu-wgpu',cwd=gpu)
fresh()
if mode=='bench':
    from bench import baseline
    link(src,scratch)
    baseline(gpu,src,run,cargo)
    sys.exit()
import platform_driver

def prepare_harvest():
    with (src/"window.rs").open("a") as f: f.write(Path("oracle/window.rs").read_text())
    with (src/"execute.rs").open("a") as f: f.write(Path("oracle/execute.rs").read_text())
    with (src/"upload.rs").open("a") as f: f.write(Path("oracle/upload.rs").read_text())
    for name in ['harvest','dictionary','conversions']: shutil.copy(f'oracle/{name}.rs',src)
    path=src/'harvest.rs'
    path.write_text(path.read_text().replace('fn portable() {','fn portable() { platform_vectors();'))
    platform_driver.harvest(src)
    # The pure configuration and dimension guard compile without a DOM.
    browser=(src/'browser.rs').read_text()
    guard=browser.split('let limit = self.raw.limits().max_texture_dimension_2d;')[1].split('let scope')[0]
    with (src/'harvest.rs').open('a') as f:
        f.write('\nfn dimensions(size: Size, limit:u32)->Result<(),String>{'+guard+'Ok(())}\n')
        f.write(browser[browser.index('fn canvas_config('):])
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod harvest; #[cfg(test)] mod conversions;\n')
prepare_harvest()
cargo=['cargo','test','--offline','--locked','-p','exact-gpu-wgpu']
run('rustc','--edition','2024','-O','oracle/escape.rs','-o',scratch/'escape')
assert run(scratch/'escape')==Path('escape_data.lsrk').read_text()
def harvest(case):
    out=run(*cargo,'--lib','harvest::'+case,'--','--exact','--nocapture',cwd=gpu)
    rows=re.findall(r'VECTOR (.+)',out)
    assert rows and '1 passed' in out
    print(case, len(rows), 'Rust vectors',flush=True)
    return out,rows

_,portable=harvest('portable')
import example_trace
example_rows=example_trace.harvest(gpu,scratch,run,mode=='record')
portable.extend(example_rows)
if mode=='record':
    _,device=harvest('device_vectors')
    vectors.write_text('\n'.join(portable+device)+'\n')
lines=vectors.read_text().splitlines()
assert portable==lines[:len(portable)] and len(lines)>len(portable)
from blend import blend
from render import render
fresh()
products,product_count=blend(gpu,run,cargo,mode=='record')
lines+=products
direct=render(gpu,run,cargo,scratch,laser,mode=='record')
if mode=='record': sys.exit()
from adapter.install import install,body
from trace import instrument,batches
from link import watch
import csv

def counts(msg):
    values=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',msg)
    assert values, msg[-1000:]
    return dict(zip(('passed','failed','ignored'),map(sum,zip(*(map(int,v) for v in values)))))

def suite(name,cmd):
    out=run(*cmd,cwd=gpu,expect=None)
    assert 'DIRECT wg_' not in out and 'PRODUCT wg_' not in out
    assert 'harvest::' not in out and 'seeded_comparisons' not in out
    assert ('WGBATCH ' in out)==(name=='observed')
    result=counts(out)
    result['command']=len(log)
    result['status']=log[-1]['status']
    result['failures']=sorted(name for names in re.findall(r'^failures:\n((?:    [\w:]+\n)+)',out,re.M)
                              for name in names.split())
    assert len(result['failures'])==result['failed']
    result['timestamps']=re.findall(r'PassTime for pass 7 missing hardware nanos: [^\n"]+',out)[:1]
    print(name,result,flush=True)
    suites[name]=result
    return out

def lean(msg):
    approved,total=map(int,re.search(r'(\d+)/(\d+)(?: CheckIr|\))',msg).groups())
    return dict(approved=approved,total=total,residual=total-approved)

def save():
    (scratch/'evidence.json').write_text(json.dumps(data,indent=2)+'\n')

suites={}
data=dict(base_snapshots=base_snapshots,exact3=env['EXACT3_PIN'],laser=env['K_PIN'],host=platform.platform(),
          rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
          commands=log,rung1=dict(native=lean(build),wasm=lean(wasm)),rung2={},rung3=suites)
all_targets=['--all-targets','--no-fail-fast']
full=cargo+all_targets+['--','--include-ignored','--test-threads=1']
kept=Path('oracle/batches.txt').read_text().splitlines()
vectors_count=len(lines)
lines+=kept
def replay_all(lines):
    clean=replay(impl,lines)
    passed=test_file(run,laser,clean)
    web=scratch/'web.lsrk'
    web.write_text(clean.read_text().replace('pub fn test_wg_','@export_abi\npub fn test_wg_'))
    run(laser,'build',web,'--release','--lean','--target=wasm32','-o',scratch/'test.wasm')
    run('node','oracle/wasm.js',scratch/'test.wasm',str(passed))
    return passed
passed=replay_all(lines)
diff=data['rung2']
diff.update(example_transitions=len(example_rows),product_observations=product_count,distinct_products=len(products),direct_render_refusals=direct,wasm_render_refusals=direct,vectors=vectors_count,fresh_portable_vectors=len(portable),saved_device_vectors=vectors_count-len(products)-len(portable),
            committed_ranges=len(kept),total_replayed=len(lines),three_arm_tests=passed,
            wasm_tests=passed,arms=['native -O3','ASan/UBSan','Pilot'])
save()
fresh()
link(src,scratch)
shutil.copy('oracle/dictionary.rs',src)
with (src/'convert.rs').open('a') as f: f.write(Path('oracle/random_conversion.rs').read_text())
# Exercise the original allocator body without manufacturing GPU objects.
execution=(src/'execute.rs').read_text()
alloc=execution[execution.index('    pub(crate) fn alloc('):execution.index('    pub(crate) fn is_empty(')]
with (src/'execute.rs').open('a') as f:
    f.write('\nstruct OriginalQueries { capacity:u32, passes:Vec<u32>, overflow:Vec<u32> }\n')
    f.write('impl OriginalQueries {\n'+alloc+'}\n'+Path('oracle/random.rs').read_text())
browser=(src/'browser.rs').read_text()
with (src/'window.rs').open('a') as f:
    f.write('\n'+browser[browser.index('fn canvas_config('):]+'\n'+Path('oracle/random_window.rs').read_text())
random=run(*cargo,'--release','--lib','seeded_comparisons','--','--nocapture',cwd=gpu)
trials,valid,quoted,formatted=map(int,re.search(r'RANDOM (\d+) (\d+) (\d+) (\d+)',random).groups())
assert trials>=1_000_000
masks,requests,refusals=map(int,re.search(r'CONVERSIONS (\d+) (\d+) (\d+)',random).groups())
assert masks>=1_000_000 and requests>=1_000_000 and 0<refusals<requests
diff.update(texture_masks=masks,buffer_masks=masks,feature_requests=requests,feature_refusals=refusals)
diff.update(batch_model=trials,query_model=trials,query_rows=trials,pipeline_jobs=trials,queue_operations=trials,window_candidates=trials,canvas_descriptors=trials,bias_pairs=trials*2,directory_find=trials,directory_edit=trials,window_setup=trials,acquire_errors=trials,native_diagnostics=trials,nonempty_diagnostics=formatted,error_spans=trials,timestamp_pairs=trials,unpad=trials,copy=trials,native_positions=trials,accepted_positions=valid,native_durations=trials,unicode_quotes=quoted)
save()
controls={
    'diagnostic':('if not error or base_validate(message)','if error or base_validate(message)'),
    'attachments':('if done==3:', 'if done!=3:'),
    'surfaces':('if got<2:', 'if got<1:'),
    'window':('if hdr and extended:', 'if hdr or extended:'),
    'convert':('if seed: return 0','if not seed: return 0'),
    'upload':('WG_RUN: u64=2097152','WG_RUN: u64=2097151'),
    'execute':('end<start:', 'end<=start:'),
    'lib':('if incoming!=generation','if incoming==generation'),
    'submit':('if tag==12 or tag==32:', 'if tag==12 and tag==32:'),
    'platform':('if present: return 1','if present: return 0'),
    'browser':('width<=limit','width<limit'),
    'directory':('if cmp==0:', 'if cmp!=0:'),
}
refused={}
for module,(before,after) in controls.items():
    original=Path(module+'.lsrk').read_text()
    assert original.count(before)==1
    original=re.sub('^from .*$', '', original, flags=re.M)
    mutant=impl.replace(original,original.replace(before,after))
    assert mutant!=impl
    names=test_file(run,laser,replay(mutant,lines),negative=True)
    assert names
    refused[module]=dict(before=before,after=after,failures=len(names),first=names[0])
replay(impl,lines)
diff['negative_controls']=refused
from mutations import audit
samples=env.get('WG_SAMPLE_DIR','oracle/mutations')
diff['kmutate_archive']=audit(samples,[name+'.lsrk' for name in controls])
diff['kmutate_fresh']='WG_SAMPLE_DIR' in env
pins=json.loads(Path('oracle/mutation-pins.json').read_text())
assert set(pins)==set(diff['kmutate_archive'])
for file,record in diff['kmutate_archive'].items():
    record['laser']=env['K_PIN'] if diff['kmutate_fresh'] else pins[file]
    assert re.fullmatch('[0-9a-f]{40}',record['laser'])
diff['kmutate_reproduce']='./check.sh mutations'
save()
fresh()
from device import joint, install_device
data['rung1']['joint_native']=lean(joint(impl,scratch,run,laser))
data['rung1']['joint_wasm']=lean(run(laser,'build',scratch/'joint/wgpu.lsrk','--release','--lean','--target=wasm32','-o',scratch/'joint/device.wasm'))
from decisions import probe as probe_answers

def mixed():
    fresh()
    link(src,scratch/'joint')
    install(src)
    platform_driver.install(src)
    install_device(gpu,scratch)
    watch(gpu)

reference=probe_answers(gpu,run,cargo,False)
platform_driver.no_adapter_build(gpu,scratch,run,False)
mixed()
diff['portable_decisions']=probe_answers(gpu,run,cargo,False,reference)
platform_driver.no_adapter_build(gpu,scratch,run,True)
diff['device_failure']=platform_driver.no_adapter_compare(scratch,run)
def portable_result(reason):
    data['not_run']={label:reason for label in [
        'device_vectors','stock','observed','adapter','live_decisions','bake',
        'supplemental_timestamps','binding_early_returns','matched_example','pool_spike',
        'capability_bypass']}
    data['suites_passed']=None
    save()
    print('Portable checks passed. Live GPU checks not run:',reason,flush=True)
    print('Evidence:',scratch/'evidence.json',flush=True)
    sys.exit()

save()
if mode=='portable': portable_result('portable mode')
fresh()
prepare_harvest()
probe=run(*cargo,'--lib','harvest::adapter_probe','--','--exact','--nocapture',cwd=gpu)
unavailable=re.search(r'ADAPTER unavailable (no adapter;[^\n]+)',probe)
if unavailable: portable_result(unavailable[1])
assert 'ADAPTER ready' in probe
raw,device=harvest('device_vectors')
assert portable+device==vectors.read_text().splitlines()
diff['fresh_device_vectors']=len(device)
live_reference=probe_answers(gpu,run,cargo,True)
fresh()
stock=suite('stock',cargo+all_targets)
platform_driver.stock_example(gpu,scratch,run)
from gates import followthrough, bypasses, pool_spike
followthrough(gpu,run,cargo,suite,'stock',scratch)
instrument(src)
observed=suite('observed',full+['--nocapture'])
spans,n=batches(observed)
diff.update(dispatch_traces=n,distinct_ranges=len(spans))
additional=sorted(set(spans)-set(kept))
if additional:
    lines+=additional
    passed=replay_all(lines)
    diff.update(total_replayed=len(lines),three_arm_tests=passed,wasm_tests=passed)
save()
mixed()
suites['live_decisions']=probe_answers(gpu,run,cargo,True,live_reference)
from retained import retained
data['retained_source']=retained(tree/'gpu/wgpu/src',src)
for p in [*src.parent.glob('tests/**/*.rs'),src/'checks.rs',src/'surfaces_tests.rs',
          *src.parent.glob('examples/*.rs'),*gpu.glob('bake/**/*.rs')]:
    assert p.read_bytes()==(tree/'gpu'/p.relative_to(gpu)).read_bytes()
assert (src/'window.rs').read_text().split('mod tests {')[1]==(tree/'gpu/wgpu/src/window.rs').read_text().split('mod tests {')[1]
def watched(name,cmd):
    path=scratch/(name+'.tsv')
    path.unlink(missing_ok=True)
    env['WG_CALLS']=str(path)
    output=suite(name,cmd)
    del env['WG_CALLS']
    calls={}
    for entry in path.read_text().splitlines():
        thread,op=entry.split('\t')
        calls.setdefault(thread,set()).add(op)
    cases=set(re.findall(r'^test ([\w:]+)(?: - should panic)? \.\.\. (?:ok|FAILED)',output,re.M))
    assert cases and any(op.startswith('wg_') for case in set(calls)&cases for op in calls[case])
    assert len(cases)==suites[name]['passed']+suites[name]['failed']
    if name=='adapter':
        assert 'wg_features' in calls['checks::seeded_capability_gate_grants_unsupported_work']
        assert 'wg_diagnostic' in calls['checks::seeded_shader_messages_keep_errors_without_inventing_coordinates']
    suites[name]['named_threads_reaching_k']=len(set(calls)&cases)
    for prefix in ('wg_', 'gd_'):
        suites[name][prefix+'threads']=sum(any(op.startswith(prefix) for op in calls[case]) for case in set(calls)&cases)
    suites[name]['no_observed_call']=sorted(cases-set(calls))
    (scratch/(name+'.tsv')).write_text('test\tcompleted_calls\n'+''.join(
        key+'\t'+' '.join(sorted(calls.get(key,('-',))))+'\n' for key in sorted(cases)))
    save()
    return calls,output
calls,output=watched('adapter',full)
suites['supplement_k_calls']=followthrough(gpu,run,cargo,suite,'adapter',scratch)
suites['refused_early_returns']=bypasses(gpu,run,cargo,calls,output)
save()
watched('bake',['cargo','test','--offline','--locked','-p','exact-gpu-bake']+all_targets+['--','--test-threads=1'])
shutil.copy('oracle/fixture.rs',src.parent/'examples')
run('cargo','run','--offline','--locked','-p','exact-gpu-wgpu','--example','fixture','--',scratch,cwd=gpu)
suites['example_decisions']=platform_driver.example(gpu,scratch,run)
suites['matched_example']='passed'
suites['pool_spike']=pool_spike(gpu,run,cargo,re.findall(r'POOL (\d+)',raw))
p=src/'convert.rs'
original=p.read_text()
p.write_text(body(original,'features_inner(','Ok(wgpu::Features::empty())'))
case='checks::seeded_capability_gate_grants_unsupported_work'
try:
    negative=run(*cargo,'--lib',case,'--','--exact',cwd=gpu,expect=1)
    assert counts(negative)['failed']==1 and case+' ... FAILED' in negative
finally:
    p.write_text(original)
suites['capability_bypass_refused']=True
data['suites_passed']=all(suites[name]['status']==0 for name in ['stock','observed','adapter','bake','stock_supplement','adapter_supplement'])
save()
print('Evidence:',scratch/'evidence.json',flush=True)
sys.exit(0 if data['suites_passed'] else 1)
