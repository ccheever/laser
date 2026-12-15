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
        import resource
        out=run(['./reference','bench::','--nocapture','--test-threads=1'])
        samples=[json.loads(x.split('PAIR',1)[1]) for x in out.splitlines() if 'PAIR' in x]
        assert len(samples)==9
        result=dict(workload='100000 mixed asset admissions with error formatting',samples=samples,
            max_child_rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,
            memory_scope='maximum of build and benchmark children in host getrusage units',k_output_bytes=128)
        print(json.dumps(result))
        Path('bench.json').write_text(json.dumps(result,indent=2)+'\n')
        sys.exit()
    import shutil
    fake=work/'recorders'
    fake.mkdir(exist_ok=True)
    run(['rustc','--edition=2021','-O',Path('oracle/tools.rs').resolve(),'-o',fake/'cargo'])
    shutil.copyfile(fake/'cargo',fake/'xcrun')
    (fake/'xcrun').chmod(0o755)
    fixture=dict(env,PATH=str(fake))
    for key in ('CARGO_ENCODED_RUSTFLAGS','RUSTFLAGS'): fixture.pop(key,None)
    out=run(['./reference','harvest','--nocapture','--test-threads=1'],environment=fixture)
    print(out[out.rindex('test result:'):])
    rows=[x.split('VECTOR',1)[1] for x in out.splitlines() if 'VECTOR' in x]
    return '\n'.join(sorted(rows))+'\n',[' '.join(args),'rustc --edition=2021 -O --test reference.rs (Cargo dependencies)','./reference']

def main():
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
    raw,commands=rust()
    (work/'actual.jsonl').write_text(raw)
    if mode==['harvest']: return
    if raw!=path.read_text(): raise ValueError('reference differs from committed vectors')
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
    result=dict(compiler_pin=env['K_PIN'],compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
        exact3_pin=env['EXACT3_PIN'],host=platform.platform(),rustc=run(['rustc','--version']).strip(),
        rung1=[build,wasm],rung2=dict(commands=commands+['laser test test.lsrk','node oracle/wasm.js world.wasm','laser test test.lsrk for each mutant'],
        vectors=len(rows),private_cases=tests.count("pub fn test_at_world_")-len(rows),passed_per_arm=tests.count("pub fn test_at_world_"),arms=['optimized','sanitized','Pilot','wasm32'],mutations=mutations),rung3=dict(claimed=False))
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
main()
