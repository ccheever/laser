import json, os, platform, re, shutil, subprocess
from pathlib import Path
from bootstrap import w, tree, workspace_env
import wave as waves

def suite(cmd,env,name):
    with (w/(name+'.log')).open('w') as log:
        print(' '.join(map(str,cmd)),flush=True)
        run=subprocess.run(cmd,env=env,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
    data=(w/(name+'.log')).read_text()
    results=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out',data)
    result=dict(command=' '.join(map(str,cmd)).replace(str(w.parent),'$CARGO_TARGET_DIR'),exit=run.returncode,
                skipped_simulator=data.count('verified compilation only'))
    if results:
        result.update(dict(zip(['passed','failed','ignored','filtered'],map(int,results[-1]))))
    if not results or run.returncode:
        result['output']=data[-2600:].replace(str(w.parent),'$CARGO_TARGET_DIR')
        result['failures']=[line for line in data.splitlines() if line.endswith(' ... FAILED')]
    print(result,flush=True)
    return result

def environment():
    env=dict(workspace_env(),SEEDS_WORK=str(w),CLANG_MODULE_CACHE_PATH=str(w/'clang'),SWIFT_MODULECACHE_PATH=str(w/'swift'))
    # Socket fixtures on macOS have a short sockaddr_un path budget.
    env['TMPDIR']=env.get('SEEDS_TEMP_ROOT', str(w.parent))
    return env

def wave_runs(binaries=None):
    env=environment()
    if platform.system()!='Darwin' or not shutil.which('xcrun'):
        return {'skip':'requires macOS, Xcode and iOS Simulator'}
    sim=w/'sim'
    sim.mkdir(exist_ok=True)
    waves.configure(w,env,sim)
    def ctl(*args):
        return subprocess.check_output(['xcrun','simctl','--set',sim,*args],text=True).strip()
    pin=json.loads((tree/'apple/tool/simulator-pin.json').read_text())
    device=ctl('create','iPhone Seed Replay',pin['device_type'],pin['runtime'])
    try:
        ctl('bootstatus',device,'-b')
        results={}
        log=w/'wave/inputs.jsonl'
        start=0
        for i in range(2):
            name=f'wave{i+1}_host_fixes'
            cmd=[binaries[i]] if binaries else ['cargo','test','--offline','--locked','-p','exact-apple-tool','--test',name,'--']
            result=suite([*cmd,'--nocapture','--test-threads=1'],env,name)
            rows=list(map(json.loads,log.read_text().splitlines())) if log.exists() else []
            result.update(swift_inputs=len(rows)-start,hunks=sum(len(row[2]) for row in rows[start:]))
            results[name]=result
            start=len(rows)
        if all(r['exit']==0 for r in results.values()):
            assert [[n,a,edit,b] for n,b,edit,a in rows]==waves.recording(tree)['observations'], 'incomplete Swift trace'
        return results
    finally:
        try: ctl('shutdown',device)
        finally: ctl('delete',device)

def overlay():
    tool=tree/'apple/tool'
    for name in ['wire.rs','wide.rs','names.rs','seed_patches.rs']:
        shutil.copyfile('oracle/adapter/'+name,tool/'src/build'/name)
    shutil.copyfile('oracle/adapter/build.rs',tool/'build.rs')
    for name in ['src/build/seed_patches_tests.rs','tests/wave1_host_fixes.rs','tests/wave2_host_fixes.rs']:
        assert (tool/name).read_bytes()==(Path(os.environ['RUST_TREE'])/'apple/tool'/name).read_bytes()

ratchet='ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result'

def reference_ratchet():
    return suite(['cargo','test','--locked','--offline','-p','exact-apple-tool','--lib',
                  '--','--exact',ratchet],environment(),'rust-ratchet')

def libraries():
    env=environment()
    return {name:suite(['cargo','test','--locked','--offline','-p',name,'--lib','--','--test-threads=1'],env,name)
            for name in ['exact-apple-tool','exact-macos']}

def binaries():
    cmd=['cargo','test','--locked','--offline','--no-run','--message-format=json','-p','exact-apple-tool',
         '--test','wave1_host_fixes','--test','wave2_host_fixes']
    with (w/'wave-build.log').open('w') as log:
        data=subprocess.check_output(cmd,cwd=tree,env=environment(),stderr=log,text=True)
    paths={r['target']['name']:r['executable'] for r in map(json.loads,data.splitlines()) if r.get('executable')}
    print('built',sorted(paths),flush=True)
    return [paths[f'wave{i}_host_fixes'] for i in (1,2)]
