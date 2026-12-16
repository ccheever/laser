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

def source():
    return re.sub(r'^from .*import .*', "", "\n".join(Path(x).read_text() for x in Path("order").read_text().splitlines()), flags=re.M)+"\n"

def lit(data):
    if isinstance(data,str): data=data.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in data)+'"'

def replay(rows):
    tests=''
    src=source()
    for i,(op,args,want,bad) in enumerate(rows):
        sig=re.search(r'pub fn at_world_'+op+r'\((.*)\) -> i64:',src)[1]
        params=[part.strip().split(':')[0] for part in sig.split(',')]
        call=[]
        body=''
        for k,v in zip(params,args):
            arg=str(v).lower() if isinstance(v,int) else lit(v)
            call.append(k+': '+arg)
        if op=='assembled':
            body+=f'\tvar t: FixedArray[u8,{len(args[0])+64*len(args[1])}]=fixed_new()\n'
            call.append('edit t: t.as_mut_slice()')
        if 'edit e' in params:
            size=len(args[0].encode()) if isinstance(args[0],str) else len(args[0])
            body+=f'\tvar e: FixedArray[u32,{16*(2+size)}]=fixed_new()\n\tvar t: FixedArray[u8,{max(1,size)}]=fixed_new()\n'
            call.extend(['edit e: e.as_mut_slice()','edit t: t.as_mut_slice()'])
        call.append('edit d: d.as_mut_slice()')
        body+=f'\tvar d: FixedArray[u8,{max(1,len(want))}]=fixed_new()\n'
        body+=f'\tlet r=at_world_{op}('+', '.join(call)+')\n'
        body+=f'\treturn r=={len(want)+(int(bad)<<32)}'
        if want: body+=f' and d.as_slice().eq_at(0,{lit(want)})'
        tests+=f'pub fn test_at_world_{op}_{i}() -> bool:\n\tfacets no_gc, fuel\n{body}\n\n'
    return tests+Path('oracle/jobs.lsrk').read_text()

def compile_k(file,*extra):
    args=['build',file,'--release','--lean',*extra]
    result=run([laser,*args],environment=native)
    match=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',result)
    if not match: raise ValueError(result[:500])
    a,b=[int(x) for x in match.groups() if x]
    return dict(command='laser '+' '.join(args),approved=a,residual=b-a)

def test(program,n,mutant=False):
    n=program.count('pub fn test_at_world_')
    (work/'test.lsrk').write_text(program)
    result=run([laser,'test','test.lsrk'],environment=native,fail=mutant)
    (work/'results.log').write_text(result)
    if mutant:
        if not re.search(r'FAIL|failed|Failure',result): raise ValueError(result[-900:])
    elif f'{n}/{n} passed' not in result or '3-arm parity' not in result: raise ValueError(result[-900:])
    print(result[-240:],flush=True)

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
    (work/'generated.rs').write_bytes(Path('oracle/generated.rs').read_bytes())
    (work/'bench.rs').write_bytes(Path('oracle/bench.rs').read_bytes())
    cmd=['rustc','-L','native=.', '-l','static=world','--edition=2021','-O','--test','reference.rs']
    for lib in libs.values(): cmd+=["-L","dependency="+str(lib.parent)]
    for name in ['toml','serde_json','tempfile']:
        cmd+=['-L','dependency='+str(libs[name].parent),'--extern',name+'='+str(libs[name])]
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
    if '14 passed; 0 failed' not in summary:
        raise ValueError('expected all original audit observations and fixture harvests')
    rows=[x.split('VECTOR',1)[1] for x in out.splitlines() if 'VECTOR' in x]
    return '\n'.join(sorted(rows))+'\n',[' '.join(args),'rustc --edition=2021 -O --test reference.rs (Cargo dependencies)','rustc -O oracle/escape.rs and compare transitions','rustc -O oracle/tools.rs -o recorders/cargo (copy as xcrun)','./reference harvest --nocapture --test-threads=1']

def main():
    before=proof_id()
    src=source()
    path=Path('oracle/vectors.jsonl')
    if mode==['replay']:
        rows=list(map(json.loads,path.read_text().splitlines()))
        return test(src+replay(rows),len(rows))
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
    if raw!=path.read_text(): raise ValueError('reference differs from committed vectors')
    generated=run(['./reference','generated::','--nocapture','--test-threads=1'])
    if 'GENERATED 1000000' not in generated: raise ValueError(generated)
    print(generated,flush=True)
    subprocess.run([sys.executable,'-B','oracle/controls/pipeline.py'],check=True)
    rows=list(map(json.loads,raw.splitlines()))
    tests=replay(rows)
    test(src+tests,len(rows))
    (work/'portable.lsrk').write_text(src+tests.replace('pub fn test_', '@export_abi\npub fn test_'))
    wasm=compile_k('portable.lsrk','--target=wasm32','--wasm-ld-arg=-zstack-size=2097152','-o','world.wasm')
    print(run(['node',Path('oracle/wasm.js').resolve(),'world.wasm',str(tests.count('pub fn test_at_world_'))]))
    mutations=json.loads(Path('oracle/faults.json').read_text())
    for a,b in mutations:
        print('Mutating',repr(a),flush=True)
        test(src.replace(a,b,1)+tests,len(rows),True)
    if before!=proof_id() or src!=source(): raise ValueError('sources changed during differential checks')
    result=dict(source_sha256=hashlib.sha256(src.encode()).hexdigest(),oracle_sha256=proof_id(),compiler_pin=env['K_PIN'],compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
        exact3_pin=env['EXACT3_PIN'],host=platform.platform(),rustc=run(['rustc','--version']).strip(),
        rung1=[build,wasm],rung2=dict(commands=commands+['laser test test.lsrk','node oracle/wasm.js world.wasm','laser test test.lsrk for each mutant'],
        harvested_tests=14,vectors=len(rows),mutants_rejected=len(mutations),generated_native=dict(command='./reference generated:: --nocapture --test-threads=1',iterations=1000000,checks_per_iteration=8,seed='0x5e1ec7'),private_cases=tests.count("pub fn test_at_world_")-len(rows),passed_per_arm=tests.count("pub fn test_at_world_"),arms=['optimized','sanitized','Pilot','wasm32'],mutations=mutations),rung3=dict(claimed=False))
    (work/'differential.json').write_text(json.dumps(result,indent=2)+'\n')
    if mode==['differential']: return
    import integration
    integration.check(True)
    collect()

def proof_id():
    h=hashlib.sha256()
    for file in sorted(Path('oracle').iterdir()):
        if file.is_file(): h.update(file.read_bytes())
    h.update(Path('oracle/controls/pipeline.py').read_bytes())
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
    survivors=[r['file']+'@'+r['line'] for r in rows if r['result']=='SURVIVED']
    reasons=Path('mutation-survivors.tsv').read_text()
    if any(name not in reasons for name in survivors): raise ValueError('unreviewed mutation survivor')
    from controls.sweep_identity import verify
    result['sampled_sweep']=dict(compiler_pins=verify([p.stem for p in reports]),command='./check.sh sweep',seed=17,max_per_file=4,files=len(reports),
        trials=len(rows),refused=sum(r['result']=='refused' for r in rows),survivors=survivors,
        provenance='Recorded kmutate samples, see oracle/sweeps and research.md')
    controls=Path('oracle/controls/results.json')
    if controls.exists():
        stock=json.loads(controls.read_text())
        if stock['exact3_pin']!=env['EXACT3_PIN']: raise ValueError('stale reference controls')
        result['reference_control']=dict(command='./check.sh controls',path=str(controls),status=stock['status'],failures=stock['failures'])
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
    failed=[case for case in evidence['tests'] if case.get('status')]
    if failed:
        for case in failed: print(case['command'],case.get('failures'),file=sys.stderr)
        sys.exit(1)

if mode==['collect']: collect()
elif mode in ([],['differential'],['build'],['harvest'],['replay'],['generated'],['adapter'],['bench']): main()
else: sys.exit('unknown world check mode')
