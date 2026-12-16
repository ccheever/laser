"""Shared driver for the two crates in this checkout. Run from either crate."""
from pathlib import Path
import hashlib, os, platform, shlex, shutil, subprocess as sp, sys, json, re

from portable import root,actor,name,crate,rust,laser,display,audit,prepare
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
if mode not in ('check','record','bench','k-only') or len(sys.argv)>2:
    raise SystemExit("usage: ./check.sh [record|bench|k-only]")
work=prepare(mode)
evidence = dict(rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
                compiler_pin=os.environ.get("K_PIN") or os.environ["LASER_PIN"],
                compiler_sha256=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest(),
                host=platform.platform(), entry=shlex.join(['./check.sh', *sys.argv[1:]]))
def group(key):
    global results
    results = evidence[key] = dict(commands=[])
def run(*cmd, refuse=False, **kw):
    results['commands'].append(display(shlex.join(list(map(str,cmd)))).replace(sys.executable,'python3'))
    if kw.get('env',{}).get('SKIP_ENTRY'):
        results['commands'][-1]='SKIP_ENTRY='+kw['env']['SKIP_ENTRY']+' '+results['commands'][-1]
    p=sp.run(cmd,stdout=sp.PIPE,stderr=sp.STDOUT,text=True,**kw)
    if (p.returncode==0)==refuse:
        print(p.stdout[-4000:])
        raise RuntimeError(results['commands'][-1])
    return p.stdout

def faults():
    # Committed K transcripts of the model's seeded faults (explore only).
    p=Path('oracle/faults.txt')
    return p.read_text() if p.exists() else ''
def source():
    return '\n'.join(Path(f).read_text() for f in Path('oracle/order').read_text().splitlines())
def compile_k(src):
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/f'lib{name}.a')
rlibs={}
def rustc(src,out,link=False):
    args=[]
    for dep in [crate,'exact-model']+(['exact-engine-wire'] if actor else []):
        lib=dep.replace('-','_')
        args+=['--extern',f'{lib}={rlibs[lib]}']
    if link:
        args+=['-L',work,'-l',f'static={name}']
    for d in sorted({p.parent for p in rlibs.values()}):
        args+=['-L','dependency='+str(d)]
    run('rustc','--edition=2021','-Cpanic=abort','-O',root/src,*args,'-o',out,cwd=rust)
def wasm(tests):
    run(laser,'build',tests,'--target=wasm32','--release','--lean','--wasm-ld-arg','-zstack-size=4194304','-o',work/'vectors.wasm')
    return int(run('node',Path(__file__).with_name('wasm.js'),work/'vectors.wasm'))

def vendored():
    # Every vendored file is a byte copy of the published port in this
    # checkout, or of a published base snapshot (R13); otherwise fail.
    exact3=Path(__file__).resolve().parents[2]
    homes={'model':exact3/'model','wire':exact3/'engine'/'wire'}
    found={}
    for f in sorted(Path('vendor').rglob('*.lsrk')):
        kind=f.parent.name
        if kind=='base':
            snaps=sorted(s.parent.name for s in (exact3/'base'/'snapshot').glob('*/'+f.name) if s.read_bytes()==f.read_bytes())
            newest=sorted(d.name for d in (exact3/'base'/'snapshot').iterdir() if d.is_dir())[-1]
            if newest not in snaps:
                raise SystemExit(f'{f} is not the newest base snapshot {newest}: matches {snaps}')
            found[str(f)]='base snapshot '+','.join(snaps)
        else:
            published=homes[kind]/f.name
            if not published.exists() or published.read_bytes()!=f.read_bytes():
                raise SystemExit(f'{f} differs from the published {display(str(published))}')
            found[str(f)]='published '+str(published.relative_to(exact3))
    return found

def main():
    group('oracle')
    if mode in ('check','record'):
        (work/'evidence.json').unlink(missing_ok=True)
    results['vendor']=vendored()
    print('vendor',results['vendor'],flush=True)
    raw=source()
    src=work/(name+'.lsrk')
    src.write_text(raw)
    snapshot=Path('oracle/vectors.txt')
    results['library']=audit(raw)
    if mode=='k-only':
        compile_k(src)
        tests=work/'vectors.lsrk'
        tests.write_text(raw+'\n'+snapshot.read_text()+'\n'+faults())
        print(audit(tests.read_text()),flush=True)
        three=json.loads(run(laser,'test',tests,'--json'))
        assert three['ok'] and set(three['arms'])=={'native-o3','native-asan-ubsan','pilot'}
        assert three['passed']==tests.read_text().count('pub fn test_')==wasm(tests)
        print(three,flush=True)
        return
    evidence['rustc']=run('rustc','--version',cwd=rust).strip()
    evidence['cargo']=run('cargo','--version',cwd=rust).strip()
    evidence['release_lto']=os.environ['CARGO_PROFILE_RELEASE_LTO']
    assert evidence['rustc'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    log=run('cargo','build','--offline','--locked','--release','--lib','--message-format=json','-p',crate,cwd=rust)
    for line in log.splitlines():
        if not line.startswith('{'): continue
        item=json.loads(line)
        if item['reason']=='compiler-artifact':
            for path in item['filenames']:
                if path.endswith(('.rlib','.dylib','.so')):
                    rlibs[item['target']['name']]=Path(path)
    print(evidence['rustc'],name,flush=True)
    if sys.argv[1:]==['bench']:
        if not actor:
            api=Path("oracle/adapter/api.rs").read_text()
            (work/"alphabet.rs").write_text(api[api.index("pub fn alphabet"):api.index("fn drive")])
            os.environ["BENCH_ALPHABET"]=str(work/"alphabet.rs")
        os.environ["K_BINDINGS"]=str(work/(name+".rs"))
        compile_k(src)
        rustc('oracle/bench.rs',work/'bench',True)
        print(run('time','-l' if sys.platform=='darwin' else '-v',work/'bench'))
        for side in ['Rust','K']:
            print(run('time','-l' if sys.platform=='darwin' else '-v',work/'bench',side))
        return
    if actor:
        sys.path.insert(0,str(root/'oracle'))
        os.environ["CARGO_MANIFEST_DIR"]=str(rust/"data/actor-api")
        import inputs
        inputs.prepare(work,rust)
    else:
        compile_k(src)
        os.environ["K_BINDINGS"]=str(work/(name+".rs"))
        original=(rust/'explore/src/lib.rs').read_text()
        wire=work/'wire.rs'
        wire.write_text(original[original.index('struct WireDoor'):original.index('#[test]')])
        os.environ['WIRE_DOOR']=str(wire)
        os.environ['GOLDEN']=str(rust/'model/golden/mutation.schedule')
        os.environ["ORIGINAL_CLI"]=str(rust/"explore/src/main.rs")
        # The `mutants` report parser, cut from the Rust CLI as probes.py does.
        cli=(rust/'explore/src/main.rs').read_text()
        ref=work/'mutants_ref.rs'
        ref.write_text('pub fn mutants(text:&str)->Result<(String,u8),String>{\n'+cli[cli.index('            let start = text'):cli.index('        _ => Err("Use model')])
        os.environ['MUTANTS_REF']=str(ref)
        os.environ["CARGO_MANIFEST_DIR"]=str(rust/"explore")
    rustc('oracle/main.rs',work/'oracle',not actor)
    vectors=(Path('oracle/replay.lsrk').read_text() if Path('oracle/replay.lsrk').exists() else '')+'\n'+run(work/'oracle')
    if actor:
        vectors=vectors.replace('ACTOR_N','10',1).replace('ACTOR_N','1000',1)
    snapshot=Path('oracle/vectors.txt')
    if mode=='record':
        snapshot=work/'vectors.txt'
        snapshot.write_text(vectors)
    assert snapshot.read_text()==vectors,'Rust vector drift'
    results.update(vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest(),cases=vectors.count('pub fn test_'))
    extra=faults()
    if extra:
        # Regenerated from Rust and compared in rung 3 (oracle/model_tests.py).
        results['faults']=dict(sha256=hashlib.sha256(extra.encode()).hexdigest(),cases=extra.count('pub fn test_'))
        vectors+='\n'+extra
    group('rung1')
    results['source_sha256']=hashlib.sha256(raw.encode()).hexdigest()
    proof=json.loads(run(laser,'verify',src,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    results.update(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
    compile_k(src)
    group('rung2')
    tests=work/'vectors.lsrk'
    tests.write_text(raw+'\n'+vectors)
    results['audit']=audit(tests.read_text())
    v=json.loads(run(laser,'test',tests,'--json'))
    assert v['ok'] and set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert v['passed']==tests.read_text().count('pub fn test_')>0
    results.update(tests=v['passed'],arms=v['arms'],mutations=[])
    print(name, v,flush=True)
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        old,new,*selected=line.split('\t')
        assert old in raw,old
        mutant=work/'mutant.lsrk'
        # Keep every helper definition; drop only the unselected tests.
        parts=re.split(r'(?=^(?:pub )?(?:fn|const|record|sum|owner) )',vectors,flags=re.M)
        subset=''.join(f for f in parts if not selected or not f.startswith('pub fn test_')
                       or any(f.startswith('pub fn test_'+k+'(') for k in selected))
        mutant.write_text(raw.replace(old,new,1)+'\n'+subset)
        failed=json.loads(run(laser,'test',mutant,'--json',refuse=True))
        assert failed['failed']>0,line
        results['mutations'].append([old,new,failed['failed']])
        print('refused',old,flush=True)
    group('wasm32')
    results['passed']=wasm(tests)
    assert results['passed']==v['passed']
    group('comparison')
    from probes import probe
    results.update(probe(root,rust,work,name,run,rustc))
    group('rung3')
    print(run(sys.executable,Path(__file__).with_name('integrate.py')))
    results.update(json.loads((work/'integration.json').read_text()))
    if extra:
        fresh=(work/'faults.txt').read_text() if (work/'faults.txt').exists() else None
        results['faults_regenerated_equal']=fresh==extra
        if mode=='check' and fresh!=extra:
            (work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
            raise SystemExit('Rust transcript drift: oracle/faults.txt differs from '+display(str(work/'faults.txt')))
    (work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print('Evidence:',work/'evidence.json',flush=True)
    if any(not value.get('passed') or value.get('exit') for value in evidence.get('rung3',{}).values() if isinstance(value,dict)):
        sys.exit(1)
main()
