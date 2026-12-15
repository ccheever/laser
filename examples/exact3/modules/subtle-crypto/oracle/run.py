"""Rebuild from the pinned sources. Only scratch copies are linked to the adapter."""
import os, platform, subprocess, sys, json, shlex, hashlib
from workspace import Path, prepare, shutil, re

root = Path.cwd()
lane = Path(os.environ['LANE_ROOT'])
scratch = lane / 'scratch'
d = scratch / root.name
d.mkdir(exist_ok=True)
tools = scratch / 'bin'
tools.mkdir(exist_ok=True)
if not (tools / 'ar').exists():
    (tools / 'ar').symlink_to(shutil.which('llvm-ar'))
os.environ['PATH'] = f'{tools}:/opt/homebrew/opt/llvm@22/bin:' + os.environ['PATH']
laser = os.environ['LASER']
work = scratch / 'stock'
name = 'exact-' + root.name
crate = work / 'modules' / root.name
oracle = root / 'oracle'
pin = Path(os.environ['KPORT'])
report = dict(rust_pin=(pin/'exact3-pin').read_text().strip(),
              compiler_pin=(pin/'compiler-pin').read_text().strip(),host=platform.platform())
commands = report['setup'] = []
bench = sys.argv[1:] == ['bench']
evidence = Path('evidence.json')


def run(*args,cwd=d,mutant=False):
    commands.append(shlex.join([str(a) for a in args]).replace(str(scratch),'$LANE_ROOT/scratch').replace(laser,'$LASER'))
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if mutant:
        if p.returncode and json.loads(p.stdout)['failed']:
            return p.stdout
    elif p.returncode == 0:
        return p.stdout
    raise RuntimeError(commands[-1]+'\n'+p.stderr[-3500:]+p.stdout[-2000:])


def canonical(s):
    return s.expandtabs(2).strip()+'\n'


def sha(s):
    return hashlib.sha256(s.encode()).hexdigest()


def proof(target):
    raw = json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
    assert raw['ok'] and raw['lean_certify_ok']
    a=raw['lean_approved_sites']
    return dict(approved=a,residual=raw['lean_total_sites']-a)


def cargo(*args,tree=work):
    return run('cargo',args[0],'--offline','--locked',*args[1:],cwd=tree)


def build():
    run(laser,'build',src,'--target=native64','--lean','--release','--emit-abi',d,'--static-lib',d/'libport.a')


prepare(lane/'rust',work,run)
sources = Path('oracle/order').read_text().splitlines()
body = '\n'.join(canonical(Path(p).read_text()) for p in sources)
src = d/'port.lsrk'
src.write_text(body)
examples = crate/'examples'
examples.mkdir(exist_ok=True)
if not bench:
    evidence.unlink(missing_ok=True)
    shutil.copyfile(oracle/'vectors.rs',examples/'vectors.rs')
    vectors = canonical(cargo('run','--quiet','-p',name,'--example','vectors'))
    (oracle/'vectors.txt').write_text(vectors)
    count = vectors.count('pub fn test_')
    assert count>0
    report['source_sha256'] = sha(body)
    two = report['rung2'] = dict(vectors=count,sha256=sha(vectors),commands=[],refused=[])
    commands = two['commands']
    test = d/'replay.lsrk'
    test.write_text(body+'\n'+vectors)
    verdict=json.loads(run(laser,'test',test,'--json'))
    assert verdict['ok'] and verdict['passed']==count
    assert set(verdict['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    two.update(arms=verdict['arms'],passed=count)
    print(name,'three arms',count,flush=True)
    for line in (oracle/'mutations').read_text().splitlines():
        old,new = line.split('|')
        assert old in body,old
        m=d/'mutant.lsrk'
        m.write_text(body.replace(old,new,1)+'\n'+vectors)
        run(laser,'test',m,'--json',mutant=True)
        two['refused'].append(line)
    assert two['refused']
    one = report['rung1'] = dict(commands=[])
    commands = one['commands']
    one['native64']=proof('native64')
    build()
    one['wasm32']=proof('wasm32')
    run(laser,'build',test,'--target=wasm32','--lean','--release','-o','replay.wasm')
    wasm=run('node',oracle/'wasm.js','replay.wasm')
    assert int(wasm.split()[-1])==count
    one['wasm_tests']=count
    print('Lean',one['native64'],'Wasm',count,'mutations',len(two['refused']),flush=True)
    evidence.write_text(json.dumps(report,indent=2)+'\n')
