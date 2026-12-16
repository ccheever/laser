import json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
from adapter.install import install
from join import joined
from integration import exercise
import faults, skip, boundary, receipts

env = os.environ
laser = env['LASER']
mode = sys.argv[1:] or ['check']
focus_module=mode[1] if len(mode)==2 and mode[0]=='focus' else ''
base = Path(env['CARGO_TARGET_DIR']).resolve() / 'test262'
base.mkdir(exist_ok=True)
work = Path(tempfile.mkdtemp(dir=base))
src = Path(env['RUST_TREE']).resolve() / 'js/test262' if 'RUST_TREE' in env else None

def run(*args, cwd=work):
    print('running',Path(args[0]).name,*args[1:4],flush=True)
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, text=True)
    if p.returncode and not p.stdout.startswith('{'):
        print(p.stdout[-3000:])
    if p.returncode and p.stdout.startswith('{'):
        report=json.loads(p.stdout)
        print(report.get("failures",[])[:4], [entry.get("error") for entry in report.get("entries",[])])
    p.check_returncode()
    return p.stdout

def replay(code):
    focus=env.get('T262_FOCUS','') if mode==['replay'] else focus_module
    cases=Path('oracle/engine.txt').read_text()+Path('oracle/vectors.txt').read_text()+Path('oracle/private.txt').read_text()
    if focus:
        expr={'lib':'realm','run':'judge|mask|verdict','stream':'meta|refuse','meta':'meta|refuse','suite':'line|resolve|hash|sample','totals':'report','main':'wire','workers':'jobs','cli':'wire|jobs','order':'wire_order|wire_features','index':'engine','shared':'engine','ibex3':'engine','vm_api':'limits'}.get(focus,'.*')
        cases=''.join(t for t in re.split('(?=pub fn test_)',cases) if re.match('pub fn test_('+expr+')',t))
    if not focus or focus in ('meta','stream','bytes'):
        code+=Path('oracle/pages.txt').read_text()
    code+=cases
    lines = Path('oracle/paths.tsv').read_text().splitlines()
    for i in range(0,len(lines) if focus in ("","suite","bytes") else 0,24):
        code += f'\npub fn test_paths_{i}() -> bool:\n'
        for row in lines[i:i+24]:
            answer,path=row.split('\t')
            if path=='""': path=''
            code += f'\tif t262_selected(b"{path}")!={answer}: return false\n'
        code += '\treturn true\n'
    (work/'tests.lsrk').write_text(code.expandtabs(2))
    result=json.loads(run(laser,'test','tests.lsrk','--json'))
    assert result['ok'] and len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    assert result['passed']==code.count('pub fn test_')
    return dict(command='laser test tests.lsrk --json', tests=result['passed'], paths=len(lines) if focus in ('','suite','bytes') else 0)

def overlay(name):
    d=work/name
    # Rebuild all package targets. Cached identical binaries can still embed
    # CARGO_MANIFEST_DIR for an earlier scratch tree through env!().
    shutil.copytree(src,d,copy_function=shutil.copyfile)
    manifest=(src/'Cargo.toml').read_text()
    for rel in ['../../plan','../value']:
        manifest=manifest.replace('"'+rel+'"','"'+str((src/rel).resolve())+'"')
    manifest+='\n[profile.release.package.exact-js-test262]\noverflow-checks=false\n'
    env['T262_CHECKED']='no'
    (d/'Cargo.toml').write_text(manifest)
    return d

def main():
    code=joined()
    if mode==['replay']:
        print(replay(code))
        return
    run(laser,'check',Path('index.lsrk').resolve())
    print(run(sys.executable,'refresh.py',Path('vendor/base').resolve(),cwd=Path('../../base').resolve()))
    for path in Path('vendor').rglob('*.lsrk'):
        rel=path.relative_to('vendor')
        if rel.parts[0]!='base':
            assert path.read_bytes()==(Path('../..')/rel).read_bytes(),rel
    run('rustc','--edition=2021','-O',Path('oracle/unicode.rs').resolve(),'-o','unicode')
    assert run(work/'unicode')==Path('unicode.lsrk').read_text()
    (work/'t262.lsrk').write_text(code)
    build=run(laser,'build','t262.lsrk','--release','--lean','--emit-abi','.','--static-lib','libt262.a')
    approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',build).groups())
    env['T262_BINDINGS']=str(work/'t262.rs')
    compiler=re.search(r'git ([a-f0-9]+)',(work/'t262.rs').read_text().splitlines()[0])[1]
    assert env['K_PIN'].startswith(compiler)
    d=overlay('oracle')
    (d/'examples').mkdir(exist_ok=True)
    aux=d/'examples/aux'
    aux.mkdir()
    for f in Path('oracle').glob('*.rs'):
        if f.name!='harvest.rs': shutil.copyfile(f, aux/f.name)
    f=d/'examples/harvest.rs'
    f.write_text(Path('oracle/harvest.rs').read_text().replace('"differential.rs"','"aux/differential.rs"'))
    shutil.copytree('oracle/adapter',aux/'adapter')
    run('cargo','rustc','--offline','--locked','--release','--example','harvest','--','-L',work,'-lstatic=t262',cwd=d)
    exe=base.parent/'release/examples/harvest'
    if mode==['vectors']:
        cases=run(exe,'vectors')
        split=cases.index('pub fn test_wire_')
        assert Path('oracle/engine.txt').read_text()==cases[:split]
        Path('oracle/vectors.txt').write_text(cases[split:])
        return
    profiles={}
    if not focus_module or focus_module=='totals':
        probe=overlay('probe')
        install(probe,work)
        shutil.copyfile(probe/'src/totals.rs',aux/'installed.rs')
        shutil.copyfile('oracle/arithmetic.rs',d/'examples/arithmetic.rs')
        for checks,debug in [('yes','no'),('no','yes')]:
            env['T262_CHECKED']=checks
            flags=['-C','overflow-checks='+checks,'-C','debug-assertions='+debug]
            run('cargo','rustc','--release','--locked','--offline','--example','arithmetic','--',
                *flags,'-L',work,'-lstatic=t262',cwd=d)
            profiles[' '.join(flags)]=int(run(base.parent/'release/examples/arithmetic'))
    if focus_module:
        print(replay(code))
        run(exe,'vectors')
        print('generated',run(exe,'quick'))
        env['T262_LIB']=str(work)
        a=overlay('focus')
        install(a,work)
        target={'ibex3':'ibex3_realm','lib':'ibex3_realm','suite':'pin','vm_api':'ibex3_realm'}.get(focus_module,'rules')
        for test in ([target,'rules'] if focus_module=='suite' else [target]):
            print(run('cargo','test','--release','--offline','--locked','--test',test,'--','--test-threads=2',cwd=a)[-150:])
        return
    if mode==['bench']:
        print(run(sys.executable,Path('oracle/measure.py').resolve(),exe,'bench'))
        return
    cases=run(exe,'vectors')
    index=cases.index('pub fn test_wire_')
    extra,cases=cases[:index],cases[index:]
    if mode==['generate']:
        Path('oracle/engine.txt').write_text(extra)
        Path('oracle/vectors.txt').write_text(cases)
    assert Path('oracle/engine.txt').read_text()==extra
    assert Path('oracle/vectors.txt').read_text()==cases
    vectors=run(exe)
    if mode==['generate']:
        Path('oracle/paths.tsv').write_text(vectors)
    assert vectors==Path('oracle/paths.tsv').read_text()
    evidence=dict(rust_pin=env['EXACT3_PIN'],laser_pin=env['K_PIN'],host=platform.platform(),
        rustc=run('rustc','--version').strip(),
        rung1=dict(command='laser build t262.lsrk --release --lean --emit-abi . --static-lib libt262.a',
                   approved=approved,residual=total-approved),
        rung2=replay(code),rung3='no dependent')
    wasm=run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
    n=int(run('node', Path('oracle/wasm.js').resolve(),'tests.wasm'))
    assert n==evidence['rung2']['tests']
    evidence['wasm']=dict(command='laser build tests.lsrk --release --lean --target=wasm32 -o tests.wasm && node oracle/wasm.js tests.wasm',passed=n)
    bad=code.replace('b"_FIXTURE"','b"_FLXTURE"')
    assert code!=bad
    try:
        replay(bad)
    except subprocess.CalledProcessError as e:
        assert json.loads(e.stdout)['failed']>0
    else:
        raise RuntimeError('accepted fixture mutation')
    evidence['rung1']['generated_by']=compiler
    evidence['rung2'].update(harvest='cargo rustc --offline --locked --release --example harvest -- -L DIR -lstatic=t262',
        vectors=['harvest','harvest vectors','harvest diff'],arms=['optimized','sanitizer','Pilot'],
        faults='laser test faults.lsrk --json',mutations_refused=1)
    evidence['rung2']['committed_cases']={name:Path('oracle/'+name+'.txt').read_text().count('pub fn test_') for name in ['engine','vectors','private']}
    evidence['rung2']['arithmetic_profiles']=profiles
    evidence['rung2']['generated_per_entry']=int(run(exe,'diff'))
    assert evidence['rung2']['generated_per_entry']>=1_000_000
    evidence['rung2']['generated_operations']=[
        'parse','paged parse','opens_strict','paged opens_strict','flag','selected',
        'directory','reason','ledger compare','table','reply','read_reply','worker publication','resolve','flagged',
        'thrown','profile global lookup','realm export']
    evidence['rung2']['faults_rejected']=faults.check(laser,work,code+Path('oracle/pages.txt').read_text().expandtabs(2))
    evidence['rung2']['verified_sweep_inputs']=receipts.verify()
    profile=base.parent/'release'
    reference=exercise(run,overlay('reference'),profile,None)
    evidence['reference']=reference[2]
    env['T262_LIB']=str(work)
    a=overlay('integrated')
    install(a,work)
    evidence['integration']=exercise(run,a,profile,reference)[2]
    evidence['integration']['adapter_builds']=boundary.controls(a,src/'src')
    refused,entries,discarded=skip.check(run,work,a,reference[1])
    evidence['integration'].update(skip_refused=refused,distinct_entries_per_test=entries,discard_refused=discarded,
        trace_command='TEST_BINARY NAME --exact --nocapture with T262_TRACE=1')
    evidence['integration']['skip_command']='cargo test --release --offline --locked --no-run --message-format=json then TEST_BINARY NAME --exact or worker_probe with T262_SKIP'
    run('cargo','clean','--offline','--locked','--release','-p','exact-js-test262',cwd=a)
    print(evidence)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

try:
    main()
finally:
    shutil.rmtree(work)
