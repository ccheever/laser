import json, os, platform, re, subprocess, sys, hashlib
from pathlib import Path

env=os.environ
work=Path(env['TMPDIR']).resolve()
laser=env['LASER']
mode=sys.argv[1:]
native=env.copy()
if 'AT_SDKROOT' in env:
    native['SDKROOT']=env['AT_SDKROOT']
def run(args,cwd=work,environment=env,fail=False):
    p=subprocess.run(args,cwd=cwd,env=environment,text=True,capture_output=True)
    if bool(p.returncode)!=fail:
        raise RuntimeError(p.stdout[-2500:]+p.stderr[-2500:])
    return p.stdout+p.stderr

from controls import recorder
from replay import source, vectors, replay, focused, test

def compile_k(file,*extra):
    args=['build',file,'--release','--lean',*extra]
    result=run([laser,*args],environment=native)
    match=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',result)
    if not match: raise ValueError(result[:500])
    a,b=[int(x) for x in match.groups() if x]
    return dict(command='laser '+' '.join(args),approved=a,residual=b-a)

def rust():
    env["CARGO_PROFILE_RELEASE_PANIC"]="unwind"
    root=Path(env['RUST_TREE']).resolve()
    args=['cargo','build','--release','--offline','--locked','-p','tempfile','-p','toml','-p','serde_json','--message-format=json']
    log=run(args,root)
    libs={}
    for line in log.splitlines():
        if not line.startswith('{'): continue
        entry=json.loads(line)
        for name in entry.get('filenames',[]):
            if name.endswith('.rlib'): libs[entry['target']['name']]=Path(name)
    if not (work/'build').exists(): (work/'build').symlink_to(root/'apple/tool/src/build')
    mod=work/'apple/tool/src/build'
    mod.mkdir(parents=True,exist_ok=True)
    if not (work/'apple/world').exists(): (work/'apple/world').symlink_to(root/'apple/world')
    for f in ('world_tests.rs','world_audit.rs','world_audit_tests.rs'):
        (mod/f).write_bytes((work/'build'/f).read_bytes())
    (mod/'world.rs').write_bytes((work/'build/world.rs').read_bytes()+Path('oracle/observe.rs').read_bytes())
    (work/'reference.rs').write_bytes(Path('oracle/reference.rs').read_bytes())
    (work/'harvest.rs').write_bytes(Path('oracle/harvest.rs').read_bytes())
    env['CARGO_MANIFEST_DIR']=str(root/'apple/tool')
    # Compile the original parsers in the generator. Only the file read and
    # process output come from the generator instead of an external process.
    audit=(mod/'world_audit.rs').read_text()
    functions=[]
    for name in ('resolve_renderer_policy', 'world_requires_assets'):
        pos=audit.index('pub(super) fn '+name+'(')
        functions.append(audit[pos:audit.index('\n}',pos)+2])
    (work/'metadata.rs').write_text('\n'.join(functions))
    world=(work/'build/world.rs').read_text()
    package=next(line for line in world.splitlines() if line.startswith('const TABLE_PACKAGE:'))
    start=world.index('    let name = TABLE_PACKAGE.replace(')
    end=world.index('    #[cfg(target_os = "macos")]',start)
    (work/'artifact.rs').write_text('{\n'+package+'\n'+world[start:end]+'    Ok(archive)\n}')
    (work/'generated.rs').write_bytes(Path('oracle/generated.rs').read_bytes())
    (work/'bench.rs').write_bytes(Path('oracle/bench.rs').read_bytes())
    cmd=['rustc','-L','native=.', '-l','static=world','--edition=2021','-O','--test','reference.rs']
    cmd.extend(recorder.flags())
    for lib in libs.values(): cmd+=["-L","dependency="+str(lib.parent)]
    for name in ['toml','serde_json','tempfile']:
        cmd+=['-L','dependency='+str(libs[name].parent),'--extern',name+'='+str(libs[name])]
    if mode in ([],['differential'],['large']):
        (work/'large.rs').write_bytes(Path('oracle/large.rs').read_bytes())
        (work/'bridge.rs').write_bytes(Path('oracle/adapter/bridge.rs').read_bytes())
        (work/'bindings.rs').write_bytes((work/'abi/world.rs').read_bytes())
        run(['large.rs' if x=='reference.rs' else x for x in cmd])
        large=run(['./large','--test-threads=1'])
        print(large,flush=True)
        (work/'large.log').write_text(large)
        if mode==['large']: sys.exit()
    run(cmd)
    if mode==['generated']:
        print(run(['./reference','generated::','--nocapture','--test-threads=1']))
        sys.exit()
    if mode==['adapter']:
        import shutil
        for file in ['world_audit.rs','bridge.rs','world_target.rs']:
            shutil.copyfile(Path('oracle/adapter')/file,mod/file)
        shutil.copyfile(work/'abi/world.rs',mod/'bindings.rs')
        (mod/'world.rs').write_text(Path('oracle/adapter/world.rs').read_text()+Path('oracle/adapter/archive.rs').read_text())
        original=Path('oracle/reference.rs').read_text().split('mod subject;')[0]
        (work/'reference.rs').write_text(original+'mod world;\n#[path="apple/tool/src/build/world_target.rs"] mod world_target;\n')
        run(cmd)
        print(run(['./reference','world::world_audit::','--test-threads=1']))
        sys.exit()
    if mode==['bench']:
        out=run(['./reference','bench::','--nocapture','--test-threads=1'])
        samples=[json.loads(x.split('PAIR',1)[1]) for x in out.splitlines() if 'PAIR' in x]
        assert len(samples)==9
        result=dict(workload='100000 mixed asset admissions with error formatting',samples=samples,
            peak_rss_bytes={arm: int(run([sys.executable,'-c',
                'import subprocess,resource,sys; subprocess.run(["./reference","bench::","--test-threads=1"],stdout=subprocess.DEVNULL,check=True); print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss * (1 if sys.platform=="darwin" else 1024))'],
                environment=dict(env,WORLD_RSS=arm))) for arm in ('rust','k')},
            memory_scope='process maximum RSS for each arm alone including the Rust test harness',k_output_bytes=128)
        print(json.dumps(result))
        Path('bench.json').write_text(json.dumps(result,indent=2)+'\n')
        sys.exit()
    import shutil
    run(['rustc','--edition=2021','-O',Path('oracle/escape.rs').resolve(),'-o','transitions'])
    if run(['./transitions'])!=Path('escape.lsrk').read_text().split('=b"')[1].split('"')[0]:
        raise ValueError('Debug escape table differs from pinned rustc')
    fake=work/'recorders'
    fake.mkdir(exist_ok=True)
    run(['rustc','--edition=2021','-O',Path('oracle/tools.rs').resolve(),'-o',fake/'cargo'])
    shutil.copyfile(fake/'cargo',fake/'xcrun')
    (fake/'xcrun').chmod(0o755)
    fixture=dict(env,PATH=str(fake))
    for key in ('CARGO_ENCODED_RUSTFLAGS','RUSTFLAGS'): fixture.pop(key,None)
    out=run(['./reference','harvest','--nocapture','--test-threads=1'],environment=fixture)
    summary=out[out.rindex('test result:'):]
    print(summary,flush=True)
    (work/'harvest.log').write_text(summary)
    if '14 passed; 0 failed' not in summary:
        raise ValueError('expected all original audit observations and fixture harvests')
    rows=[x.split('VECTOR',1)[1] for x in out.splitlines() if 'VECTOR' in x]
    return '\n'.join(sorted(rows))+'\n',[' '.join(args),'rustc --edition=2021 -O --test reference.rs (Cargo dependencies)','rustc -O oracle/escape.rs and compare transitions','rustc -O oracle/tools.rs -o recorders/cargo (copy as xcrun)','./reference harvest --nocapture --test-threads=1']

def main():
    before=proof_id()
    src=source()
    for a,b in json.loads(Path('oracle/faults.json').read_text()):
        assert a in src,a
    (work/'world.lsrk').write_text(src)
    build=compile_k('world.lsrk','--static-lib','libworld.a','--emit-abi','abi')
    print(build,flush=True)
    if mode==['build']: return
    for f in Path('vendor').rglob('*.lsrk'):
        if f.parent.name=='007':
            snap=Path('../../../base/snapshot/007')/f.name
        else:
            snap=Path('../../../base/snapshot/007/toml')/f.name
            if not snap.exists(): snap=Path('../../../base/toml')/f.name
        if f.read_bytes()!=snap.read_bytes(): raise ValueError('base snapshot mismatch '+f.name)
        print('Verified',f,'against',snap)
    raw,commands=rust()
    (work/'actual.jsonl').write_text(raw)
    if mode==['harvest']: return
    if raw!=vectors(): raise ValueError('reference differs from committed vectors')
    generated=run(['./reference','generated::','--nocapture','--test-threads=1'])
    iterations=int(re.search(r'GENERATED (\d+)',generated)[1])
    if iterations<1_000_000: raise ValueError(generated)
    def passed(name):
        return int(re.search(r'test result: ok. (\d+) passed;', (work/name).read_text())[1])
    if passed('large.log')<5: raise ValueError('missing large-input regression')
    print(generated,flush=True)
    subprocess.run([sys.executable,'-B','oracle/controls/pipeline.py'],check=True)
    rows=list(map(json.loads,raw.splitlines()))
    tests=replay(rows)
    test(src+tests)
    (work/'portable.lsrk').write_text(src+tests.replace('pub fn test_', '@export_abi\npub fn test_'))
    wasm=compile_k('portable.lsrk','--target=wasm32','--wasm-ld-arg=-zstack-size=2097152','-o','world.wasm')
    print(run(['node',Path('oracle/wasm.js').resolve(),'world.wasm',str(tests.count('pub fn test_at_world_'))]))
    from controls import guards
    guard_tests=guards.check()
    mutations=json.loads(Path('oracle/faults.json').read_text())
    rejected=[]
    for a,b in mutations:
        print('Mutating',repr(a),flush=True)
        name=next(Path(x).stem for x in Path("order").read_text().splitlines() if a in Path(x).read_text())
        small=focused(name,rows)
        fast=a in small and test(small.replace(a,b,1),True)
        if not fast and not test(src.replace(a,b,1)+tests,True):
            raise ValueError("surviving mutation "+a)
        failures=re.findall(r'FAIL (test_at_world_\w+)',(work/'results.log').read_text())
        if len(rejected)<2 and len(failures)<2: raise ValueError("missing audit witnesses")
        rejected.append(dict(module=name,fast=fast,witnesses=failures))
    if before!=proof_id() or src!=source(): raise ValueError('sources changed during differential checks')
    result=dict(source_sha256=hashlib.sha256(src.encode()).hexdigest(),oracle_sha256=proof_id(),compiler_pin=env['K_PIN'],compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
        exact3_pin=env['EXACT3_PIN'],host=platform.platform(),rustc=run(['rustc','--version']).strip(),
        rung1=[build,wasm],rung2=dict(commands=commands+['laser test test.lsrk','node oracle/wasm.js world.wasm','laser test test.lsrk for each mutant'],
        harvested_tests=passed('harvest.log'),vectors=len(rows),mutants_rejected=len(rejected),mutation_results=rejected,guard_tests=guard_tests,
        recorder_flags=recorder.flags(),adapter_tests=dict(command='./large --test-threads=1',passed=passed('large.log'),input_bytes=268435454),generated_native=dict(command='./reference generated:: --nocapture --test-threads=1',iterations=iterations,checks_per_iteration=11,seed='0x5e1ec7'),private_cases=tests.count("pub fn test_at_world_")-len(rows),passed_per_arm=tests.count("pub fn test_at_world_"),arms=['optimized','sanitized','Pilot','wasm32'],mutations=mutations),rung3=dict(claimed=False))
    (work/'differential.json').write_text(json.dumps(result,indent=2)+'\n')
    if mode==['differential']: return
    import integration
    integration.check(True)
    collect()

def proof_id():
    h=hashlib.sha256()
    for file in sorted(Path('oracle').iterdir()):
        if file.is_file(): h.update(file.read_bytes())
    for name in ('pipeline','gate','guards','sweep_identity','recorder'):
        h.update(Path('oracle/controls/'+name+'.py').read_bytes())
    return h.hexdigest()

def collect():
    import integration
    result=json.loads((work/'differential.json').read_text())
    actual=hashlib.sha256(source().encode()).hexdigest()
    if result['source_sha256']!=actual or result['oracle_sha256']!=proof_id() or result['compiler_pin']!=env['K_PIN'] or result['exact3_pin']!=env['EXACT3_PIN'] or result['compiler_sha256']!=hashlib.sha256(Path(laser).read_bytes()).hexdigest():
        raise ValueError('stale differential proof')
    evidence=json.loads((work/'integration.json').read_text())
    if evidence['signature']!=integration.signature() or hashlib.sha256((work/'world.lsrk').read_bytes()).hexdigest()!=actual:
        raise ValueError('stale integration proof')
    pipeline=json.loads((work/'pipeline.json').read_text())
    if pipeline['signature']!=integration.signature() or pipeline['harness_sha256']!=hashlib.sha256(Path('oracle/controls/pipeline.py').read_bytes()).hexdigest():
        raise ValueError('stale pipeline proof')
    result['rung2']['driver']=pipeline
    result['rung2']['commands'].append('python3 -B oracle/controls/pipeline.py')
    result['rung3']=evidence
    if len(evidence['tests'])!=4: raise ValueError('missing integration suite')
    import csv
    reports=sorted(Path('oracle/sweeps').glob('*.tsv'))
    if {p.stem for p in reports}!={Path(f).stem for f in Path('order').read_text().splitlines() if not f.startswith('vendor/')}:
        raise ValueError('missing implementation sweep')
    rows=[row for f in reports for row in csv.DictReader(f.read_text().splitlines(),delimiter='\t')]
    if any(r['result'] not in ('refused','SURVIVED') for r in rows): raise ValueError('incomplete sweep')
    survivors=[r['file']+'@'+r['line'] for r in rows if r['result']=='SURVIVED']
    reasons=Path('mutation-survivors.tsv').read_text()
    covered={'manifest.lsrk@123':'contacts_allocation','manifest.lsrk@160':'artifact_cursor'}
    verified=[name for name in survivors if covered.get(name) in result['rung2']['guard_tests']]
    if any(name not in reasons and name not in verified for name in survivors):
        raise ValueError('unreviewed mutation survivor')
    from controls.sweep_identity import verify
    result['sampled_sweep']=dict(compiler_pins=verify([p.stem for p in reports]),command='./check.sh sweep',seed=17,limits={p.stem:len(p.read_text().splitlines())-1 for p in reports},files=len(reports),
        trials=len(rows),refused=sum(r['result']=='refused' for r in rows),survivors=survivors,rejected_by_guard_tests=verified,
        provenance='Recorded kmutate samples, see oracle/sweeps and research.md')
    controls=Path('oracle/controls/results.json')
    if controls.exists():
        stock=json.loads(controls.read_text())
        if stock['exact3_pin']!=env['EXACT3_PIN']: raise ValueError('stale reference controls')
        result['reference_control']=dict(command='./check.sh controls',path=str(controls),status=stock['status'],failures=stock['failures'])
    from controls import gate
    gate.self_test()
    evidence['comparison']=gate.verify(evidence['tests'])
    print('Integration comparison',evidence['comparison'],flush=True)
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')

if mode==['collect']: collect()
elif mode in ([],['differential'],['large'],['build'],['harvest'],['replay'],['generated'],['adapter'],['bench']): main()
else: sys.exit('unknown world check mode')
