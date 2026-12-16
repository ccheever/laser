import json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
from adapter.install import install
from join import joined

env = os.environ
laser = env['LASER']
mode = sys.argv[1:] or ['check']
base = Path(env['CARGO_TARGET_DIR']).resolve() / 'test262'
base.mkdir(exist_ok=True)
work = Path(tempfile.mkdtemp(dir=base))
src = Path(env['RUST_TREE']).resolve() / 'js/test262' if 'RUST_TREE' in env else None

def run(*args, cwd=work):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, text=True)
    if p.returncode and not p.stdout.startswith('{'):
        print(p.stdout[-3000:])
    p.check_returncode()
    return p.stdout

def replay(code):
    focus=env.get('T262_FOCUS','')
    cases=Path('oracle/engine.txt').read_text()+Path('oracle/vectors.txt').read_text()+Path('oracle/private.txt').read_text()
    if focus:
        expr={'lib':'realm','run':'judge|mask|verdict','meta':'meta|refuse','suite':'line|resolve|hash|sample','totals':'report','main':'wire','cli':'wire','ibex3':'engine','vm_api':'limits'}.get(focus,'.*')
        cases=''.join(t for t in re.split('(?=pub fn test_)',cases) if re.match('pub fn test_('+expr+')',t))
    code+=cases
    lines = Path('oracle/paths.tsv').read_text().splitlines()
    for i in range(0,len(lines) if focus in ("","suite","bytes") else 0,24):
        code += f'\npub fn test_paths_{i}() -> bool:\n'
        for row in lines[i:i+24]:
            answer,path=row.split('\t')
            code += f'\tif t262_selected(b"{path}")!={answer}: return false\n'
        code += '\treturn true\n'
    (work/'tests.lsrk').write_text(code.expandtabs(2))
    result=json.loads(run(laser,'test','tests.lsrk','--json'))
    assert result['ok'] and len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    return dict(command='laser test tests.lsrk --json', tests=result['passed'], paths=len(lines))

def overlay(name):
    d=work/name
    shutil.copytree(src,d,dirs_exist_ok=True)
    manifest=(src/'Cargo.toml').read_text()
    for rel in ['../../plan','../value']:
        manifest=manifest.replace('"'+rel+'"','"'+str((src/rel).resolve())+'"')
    (d/'Cargo.toml').write_text(manifest)
    return d

def main():
    code=joined()
    if mode==['replay']:
        print(replay(code))
        return
    print(run(sys.executable,'refresh.py',Path('vendor/base').resolve(),cwd=Path('../../base').resolve()))
    run('rustc','--edition=2021','-O',Path('oracle/unicode.rs').resolve(),'-o','unicode')
    assert run(work/'unicode')==Path('unicode.lsrk').read_text()
    (work/'t262.lsrk').write_text(code)
    build=run(laser,'build','t262.lsrk','--release','--lean','--emit-abi','.','--static-lib','libt262.a')
    approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',build).groups())
    env['T262_BINDINGS']=str(work/'t262.rs')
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
    evidence['rung2']['mutations_refused']=1
    evidence['rung2']['generated_per_entry']=int(run(exe,'diff'))
    env['T262_LIB']=str(work)
    a=overlay('integrated')
    install(a,work)
    output=run('cargo','test','--release','--offline','--locked','--','--test-threads=2',cwd=a)
    counts=[int(n) for n in re.findall(r'test result: ok. (\d+) passed',output)]
    assert len(counts)==len(list((src/'tests').glob('*.rs'))) and all(counts)
    evidence['integration']=dict(command='cargo test --release --offline --locked -- --test-threads=2',passed=counts)
    print(evidence)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

try:
    main()
finally:
    shutil.rmtree(work)
