"""Rebuild in an isolated copy. No generated code goes in the reference tree."""
import struct, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
laser = os.environ['LASER']
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
work = target.parent / 'door-check'
work.mkdir(exist_ok=True)
tree = work / 'exact'
# Workspaces live under the supplied Cargo output, never in the reference.
if tree.exists():
    shutil.rmtree(tree)
shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
(tree/'modules/door/src/lib.rs').touch()
crate = tree / 'modules/door'
examples = crate / 'examples'
examples.mkdir(exist_ok=True)
from audit import audit
pins=Path(os.environ['KPORT']) if 'KPORT' in os.environ else Path(laser).resolve().parents[4]
def pin(name):
    value=subprocess.check_output(['cat',pins/name],text=True).strip()
    assert re.fullmatch('[a-f0-9]{40}',value)
    return value
version=subprocess.check_output(['rustc','--version'],text=True).strip()
assert version.split()[1]==re.search(r'channel\s*=\s*"([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1],version
report = dict(rust_pin=pin('exact3-pin'), compiler_pin=pin('compiler-pin'), rustc=version,
              provenance=['cat $KPORT/exact3-pin','cat $KPORT/compiler-pin','rustc --version'],
              compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              host=platform.platform())
bench = sys.argv[1:] == ['bench']
if not bench:
    Path('evidence.json').unlink(missing_ok=True)
stage = report['rung1'] = dict(commands=[])

def run(*args, cwd=work, mutation=False):
    cmd = shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(root),'$DOOR')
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
        p = subprocess.run(['time','-f','%M',target/'release/examples/baseline',arm],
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
core = '\n'.join(Path(f'{name}.lsrk').read_text() for name in Path('order').read_text().split())
store = work / 'store.lsrk'
store.write_text(core)
run(laser,'build',store,'--release','--lean','--owner','DoorStore','--emit-abi',work,'--static-lib',work/'libstore.a')
proof = json.loads(run(laser,'verify',store,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
stage['store'] = dict(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
schema_root=Path('vendor/modules/schema')
paths=[Path(p) if p.startswith('vendor/') else schema_root/p for p in (schema_root/'order').read_text().split()]
dependency=work/'dependency.lsrk'
dependency.write_text('\n'.join(re.sub(r'(?m)^from .* import .*','',p.read_text()).expandtabs(2) for p in paths)+'\n'+Path('schema_bridge.lsrk').read_text().expandtabs(2))
run(laser,'build',dependency,'--symbol-prefix','doorms','--lean','--release','--emit-abi',work,'--static-lib',work/'libdependency.a')
proof = json.loads(run(laser,'verify',dependency,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
stage['schema'] = dict(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
stage['audit'] = dict(owner=audit(core),schema=audit(dependency.read_text()))
stage['store']['sha256']=hashlib.sha256(core.encode()).hexdigest()
stage['schema']['sha256']=hashlib.sha256(dependency.read_bytes()).hexdigest()
stage = report['rung2'] = dict(commands=[])
shutil.copyfile('oracle/vectors.rs',examples/'vectors.rs')
shutil.copyfile('oracle/lease.rs',examples/'lease.rs')
fixture = (crate/'src/tests.rs').read_text()
(examples/'fixture.inc').write_text(fixture[fixture.index('fn all_targets'):fixture.index('fn make_door')])
shutil.copyfile('oracle/calls.rs',examples/'calls.rs')
shutil.copyfile('oracle/extra.rs',examples/'extra.rs')
shutil.copytree(examples,work/'inputs',dirs_exist_ok=True)
baseline=cargo('test','-p','exact-module-doubles','--lib')
assert re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',baseline)==[('15','0'),('4','0')],baseline
stage.update(reference_door=15,reference_doubles=4)
raw = cargo('run','-q','--example','vectors')
Path('oracle/vectors.txt').write_text(raw)
tests = {}
cases = {}
for line in raw.splitlines():
    if line.startswith('observe '):
        continue
    if line.startswith('message '):
        _,code,reason=line.split(' ',2)
        n,m=(17,16) if code=='3' else (1,0)
        literal=''.join(f'\\x{x:02x}' for x in reason.encode())
        tests['message'+code] = f'@export_abi\npub fn test_message{code}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,256]=fixed_new()\n\tlet n=door_reason(code: {code},n: {n},m: {m},a: b"@exact/demo",b: b"outerRetained",c: b"limit",edit dst: dst.as_mut_slice())\n\tif n!={len(reason.encode())}: return false\n\treturn dst.as_slice().eq_at(0,b"{literal}")\n'
    elif line.startswith(('path ', 'url ')):
        name,ok,raw_input = line.split(' ',2)
        key = name+str(sum(n.startswith(name) for n in tests))
        literal = ''.join(f'\\x{x:02x}' for x in raw_input.encode())
        if name=='path':
            call = f'door_path(prefix: b"app:/allowed",raw: b"{literal}",edit dst: dst.as_mut_slice())'
        else:
            call = f'door_origin(raw: b"{literal}",scheme: b"https",host: b"api.example",port: 443)'
        tests[key] = f'@export_abi\npub fn test_{key}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,128]=fixed_new()\n\treturn {call}=={ok}\n'
    elif line.startswith('origin '):
        name,x,result = line.split()
        tests[name+x] = f'@export_abi\npub fn test_{name}_{x}() -> bool:\n\tfacets no_gc\n\treturn door_interactive({x})=={result}\n'
    elif line.startswith('case '):
        case = line.split()[1]
        cases[case] = bytearray()
    else:
        op,expected,values = line.split(' ',2)
        args = json.loads(values)
        cases[case] += struct.pack('<BB'+'Q'*(len(args)+1),int(op),len(args),*args,int(expected))
portable = '\n'.join(Path(f'{name}.lsrk').read_text() for name in ['vendor/grants/text','vendor/grants/sha256','vendor/grants/paths','scope','lib','vendor/base/number','messages'])
wasm = work/'portable.lsrk'
wasm.write_text(portable+'\n'+'\n'.join(tests.values()))
stage['audit']=audit(wasm.read_text())
run(laser,'build',wasm,'--release','--lean','--target=wasm32','-o','portable.wasm')
stage['wasm_passed'] = int(run('node',root/'oracle/wasm.js','portable.wasm'))
assert stage['wasm_passed']==len(tests)
for name,data in cases.items():
    literal = ''.join(f'\\x{x:02x}' for x in data)
    tests[name] = f'pub fn test_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn door_replay(b"{literal}")\n'
private = sorted(Path('oracle/private').glob('*.lsrk'))
for p in private:
    tests['private_'+p.stem]=p.read_text()
stage['private_tests']=len(private)
body = core+'\n'+Path('oracle/replay.lsrk').read_text()
test = work / 'replay.lsrk'
test.write_text(body+'\n'+'\n'.join(tests.values()))
v = json.loads(run(laser,'test',test,'--json'))
assert v['ok'] and v['passed']==len(tests)>0
assert set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
stage.update(arms=v['arms'],passed=v['passed'],refused={})
stage['observations'] = sum(not line.startswith(('case ','observe ')) for line in raw.splitlines())
print('replayed',v['passed'],'cases',flush=True)
for line in Path('oracle/mutations').read_text().splitlines():
    name,old,new = line.split('\t')
    src = portable if name.startswith(('origin','message','url','path')) else body
    assert src.count(old)==1 and name in tests and old!=new,(name,old)
    mutant = work/('mutant'+str(len(stage['refused']))+'.lsrk')
    mutant.write_text(src.replace(old,new,1)+'\n'+tests[name])
    stage['refused'][name+' '+old] = run(laser,'test',mutant,'--json',mutation=True)
print(v['passed'],'tests,',len(stage['refused']),'mutations refused',flush=True)
stage = report['rung3'] = dict(commands=[])
import integrate
# Negative control for the integrated path. Invert the live-session
# check, then require test failures in both packages with that library.
bad = work/'negative'
bad.mkdir(exist_ok=True)
gate = 'if s.e!=0: return 10'
assert core.count(gate)==1
(bad/'store.lsrk').write_text(core.replace(gate,'if s.e==0: return 10'))
run(laser,'build',bad/'store.lsrk','--release','--lean','--owner','DoorStore','--emit-abi',bad,'--static-lib',work/'libfault.a')
integrate.install(work,rust,crate,root)
build=crate/'build.rs'
positive=build.read_text()
shutil.copyfile(bad/'store.rs',crate/'src/native.rs')
build.write_text(positive.replace('static=store','static=fault'))
negative=['cargo','test','--offline','--locked','--lib','--no-fail-fast','-p','exact-module-door','-p','exact-module-doubles']
stage['commands'].append(shlex.join(negative))
control=subprocess.run(negative,cwd=tree,text=True,capture_output=True)
failed=re.findall(r'^test (.+?) \.\.\. FAILED$',control.stdout,re.M)
assert control.returncode and any('typed_buffer' in name for name in failed) and any('l1_durable' in name for name in failed),control.stdout+control.stderr
stage['inverted_live_session_failures']=sorted(failed)
print('negative control',len(failed),'tests rejected the inverted session gate',flush=True)
shutil.copyfile(work/'store.rs',crate/'src/native.rs')
build.write_text(positive)
log=cargo('test','-p','exact-module-doubles')
results=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)
assert results[:2]==[('15','0'),('4','0')],log
stage.update(door=15,doubles=4,ignored=0,passed=re.findall(r'^test (.+?) \.\.\. ok$',log,re.M))
stage['passed'].sort()
shutil.copytree(work/'inputs',examples)
overlay = cargo('run','-q','--example','vectors')
if overlay!=raw:
    import difflib
    raise RuntimeError(''.join(difflib.unified_diff(raw.splitlines(True),overlay.splitlines(True)))[:3000])
stage['matched_lines']=len(raw.splitlines())
stage['full_values']=sum(line.startswith('observe ') for line in raw.splitlines())
stage['vector_sha256']=hashlib.sha256(raw.encode()).hexdigest()
print('integration',results[:2],stage['matched_lines'],'matched lines',flush=True)
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
