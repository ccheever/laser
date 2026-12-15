"""Rebuild in an isolated copy. No generated code goes in the reference tree."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
laser = os.environ['LASER']
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
work = target.parent / 'door-check'
work.mkdir(exist_ok=True)
tree = work / 'exact'
if tree.exists():
    shutil.rmtree(tree)
shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('.git'))
crate = tree / 'modules/door'
examples = crate / 'examples'
examples.mkdir(exist_ok=True)
report = dict(rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
              compiler_pin='dc92ac9bdf9c69cb80b57c2959c232341494323a',
              compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              host=platform.platform())
bench = sys.argv[1:] == ['bench']
if not bench:
    Path('evidence.json').unlink(missing_ok=True)
stage = report['rung1'] = dict(commands=[])

def run(*args, cwd=work, mutation=False):
    cmd = shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK')
    stage['commands'].append(cmd)
    p = subprocess.run(args,cwd=cwd,text=True,capture_output=True)
    if mutation and p.returncode and '"failed"' in p.stdout:
        v = json.loads(p.stdout)
        if v['failed'] > 0:
            return v['failed']
    if p.returncode or mutation:
        raise RuntimeError(cmd+'\n'+p.stderr[-4000:]+p.stdout[:1300])
    return p.stdout

def cargo(verb,*args):
    return run('cargo',verb,'--offline','--locked','-p','exact-module-door',*args,cwd=tree)

body = Path('lib.lsrk').read_text()
lib = work / 'origin.lsrk'
lib.write_text(body)
shutil.copyfile('oracle/origins.rs',examples/'origins.rs')
run(laser,'build',lib,'--lean','--release','--emit-abi',work,'--static-lib',work/'liborigin.a')
if bench:
    (examples/'baseline.rs').write_text('#[path="'+str(work/'origin.rs')+'"] mod native;\n'+Path('oracle/bench.rs').read_text())
    cargo('rustc','--release','--example','baseline','--','-Lnative='+str(work),'-lstatic=origin')
    def sample(arm):
        p = subprocess.run(['/usr/bin/time','-f','%M',target/'release/examples/baseline',arm],
                           capture_output=True,text=True,check=True)
        return [int(p.stdout),int(p.stderr)]
    for arm in ['rust','k']:
        sample(arm)
    pairs = [{a:sample(a) for a in (['rust','k'] if i%2 else ['k','rust'])} for i in range(7)]
    data = dict(workload='interactive auth, five origins x 1M',units=['ns','process peak KiB'],pairs=pairs)
    print(json.dumps(data))
    Path('oracle/baseline.json').write_text(json.dumps(data,indent=2)+'\n')
    sys.exit()

proof = json.loads(run(laser,'verify',lib,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
stage.update(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
run(laser,'build',lib,'--lean','--release','--target=wasm32','-o','origin.wasm')
stage = report['rung2'] = dict(commands=[])
shutil.copyfile('oracle/vectors.rs',examples/'vectors.rs')
raw = cargo('run','-q','--example','vectors')
Path('oracle/vectors.txt').write_text(raw)
tests = []
for line in raw.splitlines():
    name,x,result = line.split()
    tests.append(f'pub fn test_{name}_{x}() -> bool:\n\tfacets no_gc\n\treturn door_interactive({x})=={result}\n')
test = work / 'replay.lsrk'
test.write_text(body+'\n'+'\n'.join(tests))
v = json.loads(run(laser,'test',test,'--json'))
assert v['ok'] and v['passed']==len(tests)>0
assert set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
stage.update(arms=v['arms'],passed=v['passed'],refused={})
for line in Path('oracle/mutations').read_text().splitlines():
    name,old,new = line.split('\t')
    assert old in body,old
    mutant = work/'mutant.lsrk'
    mutant.write_text(body.replace(old,new,1)+'\n'+'\n'.join(tests))
    stage['refused'][name] = run(laser,'test',mutant,'--json',mutation=True)
print(v['passed'],'tests,',len(stage['refused']),'mutations refused',flush=True)
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
