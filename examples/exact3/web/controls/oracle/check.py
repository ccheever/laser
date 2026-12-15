import os, sys, shutil, json, subprocess, statistics, platform, random, shlex
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR']).resolve()
rust = Path(env['RUST_TREE']).resolve()
laser = env['LASER']
mode = (sys.argv[1:] or ['check'])[0]
ev = dict(rust_pin=env['EXACT3_PIN'], compiler_pin=env['K_PIN'], host=platform.platform())
stage = ev['rung1'] = dict(commands=[])

def run(*args, reject=False, **kwargs):
    label = shlex.join(list(map(str,args)))
    for path, name in [(laser,'LASER'),(work,'TMPDIR'),(rust,'RUST_TREE')]:
        label = label.replace(str(path),'$'+name)
    stage['commands'].append(label)
    p = subprocess.run(args, text=True, capture_output=True, **kwargs)
    if bool(p.returncode) != reject:
        raise RuntimeError(label+'\n'+p.stdout[-2500:]+p.stderr[-2500:])
    return p.stdout

def vectors(name, data):
    path = Path('oracle', name+'.tsv')
    if mode=='harvest':
        path.write_text(data)
    assert path.read_text()==data, name
    return data.splitlines()

def reader():
    src = (rust/'web/src/control/text.rs').read_text()
    (work/'reader.rs').write_text(src[src.index('#[derive'):src.index('impl Hooks')])
    env['CONTROL_READER'] = str(work/'reader.rs')
    env['BINDINGS'] = str(work/'controls.rs')
    args = ['rustc','--edition=2021','-O','oracle/reader.rs','-o',work/'reader']
    if mode=='bench':
        run(*args,'--cfg','bench','-L',work,'-lstatic=controls')
        p = subprocess.run([work/'reader'],text=True,capture_output=True,check=True)
        rows = [list(map(int,r.split())) for r in p.stdout.splitlines()]
        rng = random.Random(1172)
        def paired(index):
            deltas = [100*(r[index]/r[0]-1) for r in rows]
            b = sorted(statistics.median(rng.choices(deltas,k=len(rows))) for _ in range(4000))
            return [statistics.median(deltas),b[99],b[3899]]
        ev.update(workload='reader_join', memory=p.stderr.strip(), rust_k_repeat_ns=rows,
                  k_percent_median_ci95=paired(1), rust_repeat_percent=paired(2))
        print(json.dumps(ev,indent=2))
        Path('baseline.json').write_text(json.dumps(ev,indent=2)+'\n')
        sys.exit()
    run(*args)
    rows = vectors('reader',run(work/'reader'))
    stage['joins']=len(rows)
    tests=[]
    for i,line in enumerate(rows):
        a,b,c,s = line.split('\t')
        tests.append(f'pub fn test_web_controls_join_{i}() -> bool:\n\treturn web_control_reader_join(a: {a}, b: {b})=={c}\n')
    return '\n'.join(tests)

def build():
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    version = sorted(p.name for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())[-1]
    for vendor in sorted((Path('vendor/base')/version).glob('*.lsrk')):
        assert vendor.read_bytes()==(Path('../../base/snapshot')/version/vendor.name).read_bytes()
        shutil.copyfile(vendor,work/vendor.name)
    print('vendor matches base',version,flush=True)
    stage['base']=version
    src = work/'controls.lsrk'
    src.write_text('\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk'))))
    for target in ['native64','wasm32']:
        v=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
        assert v['ok'] and v['lean_certify_ok'] and v['verification_mode']=='lean4'
        n=v['lean_approved_sites']
        stage[target]=dict(approved=n,residual=v['lean_total_sites']-n)
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libcontrols.a')
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'controls.wasm')
    return src.read_text()

def replay(k, tests):
    src = work/'replay.lsrk'
    src.write_text(k+'\n'+tests)
    v=json.loads(run(laser,'test',src,'--json'))
    assert v['ok'] and v['passed']==tests.count('pub fn test_web_')
    assert v['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=v['passed'],arms=v['arms'])
    print(v,flush=True)
    stage['refused']=[]
    for name,old,new in [('join','if a==b: return a','if a==b: return 4')]:
        assert k.count(old)==1
        src.write_text(k.replace(old,new)+'\n'+tests)
        assert json.loads(run(laser,'test',src,'--json',reject=True))['failed']
        stage['refused'].append(name)

if __name__=='__main__':
    ev['rustc']=run('rustc','--version').strip()
    k=build()
    stage=ev['rung2']=dict(commands=[])
    from vectors import hooks,needs,admission,reports
    import cold
    assert cold.reference(work,rust,run)==Path("oracle/cold.tsv").read_text()
    tests=cold.tests()+reader()+hooks()+needs()+admission()+reports()+Path("oracle/private.lsrk").read_text()
    replay(k,tests)
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
