from pathlib import Path
import signing, parts, overlay, audit, bypass as negative
import json, os, platform, re, subprocess, sys, tempfile

env = os.environ
laser = env['LASER']
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'android-tool'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
sources = [Path('vendor/base')/(part+'.lsrk') for part in 'text fields number radix pull json digest toml/position toml/reader'.split()]
sources += sorted(Path('.').glob('*.lsrk'))+sorted(Path('native_views').glob('*.lsrk'))
sources += [Path('vendor')/(p+'.lsrk') for p in ['plan/code/layout','engine/core-plan/types','modules/schema/wire','modules/schema/android','engine/core-plan/display/common','engine/core-plan/display/promotions','engine/core-link/predicates']]
vectors = Path('oracle/world.vec')

def run(*cmd, **kw):
    result = subprocess.run(cmd, stdout=subprocess.PIPE, text=True, **kw)
    if result.returncode:
        print(result.stdout[-3000:], file=sys.stderr)
        result.check_returncode()
    return result.stdout

def joined():
    return '\n'.join('\n'.join(line.expandtabs(2) for line in f.read_text().splitlines() if not line.startswith('from ')) for f in sources)+"\n"+signing.source().expandtabs(2)

def literal(data):
    return 'b"' + ''.join('\\x%02x'%c for c in data) + '"'

def replay():
    yield Path("oracle/state.lsrk").read_text()
    yield Path("oracle/gradle.lsrk").read_text()
    yield Path("oracle/fixture.lsrk").read_text()
    yield Path("oracle/tool.lsrk").read_text()
    yield Path("oracle/verify.lsrk").read_text()
    yield Path("oracle/activity.lsrk").read_text()
    yield from parts.replay(literal)
    for i,row in enumerate(vectors.read_text().splitlines()):
        data, expected = row.split(' ')
        yield 'pub fn test_world_%d() -> bool:\n\treturn at_world_stem(%s)==%s\n'%(i,literal(bytes.fromhex(data)),expected)
    yield 'pub fn test_utf8_refusal() -> bool:\n\treturn at_world_stem(b"\\xff")==0x300000000\n'

class Disagreement(Exception): pass

def test(source, path):
    path.write_text(source+'\n'+'\n'.join(replay()).expandtabs(2))
    r = subprocess.run([laser,'test',path,'--json'],text=True,stdout=subprocess.PIPE)
    if r.returncode and mode=='mutant':
        sys.exit(1)
    report = json.loads(r.stdout)
    if not report['ok']:
        if path.stem!="fault": print(report)
        raise Disagreement('three-arm mismatch')
    return {k:v for k,v in report.items() if k!='elapsed_ms'}

if mode=="local":
    test(joined(),work/"suite.lsrk")
    sys.exit()
if mode=="mutant":
    with tempfile.TemporaryDirectory(dir=work) as d:
        test(joined(),Path(d)/'test.lsrk')
    sys.exit()

tree = Path(env.get('RUST_TREE','.') if mode=='build' else env['RUST_TREE']).resolve()
crate = tree/'android/tool'
src = crate/'src'
env['AT_WORLD'] = str(src/'world_table.rs')
env['AT_BIND'] = str(work/'abi/android.rs')
source = joined()
audit_counts=audit.scan(source)
print('source audit',audit_counts,flush=True)
module = work/'android.lsrk'
module.write_text(source)
lib = work/'libandroid.a'
for path in Path('vendor/base').rglob('*.lsrk'):
    snapshot = sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
    assert path.read_bytes()==(snapshot/path.relative_to("vendor/base")).read_bytes(),path
    print(path,snapshot.name,flush=True)
build = json.loads(run(laser,'build',module,'--release','--lean','--emit-abi',work/'abi','--static-lib',lib,'--json'))
if mode=='build':
    print(build)
    sys.exit()
bench = work/'world'
cmd = ['rustc','--edition=2021','-O','-L',str(work),'-l','static=android','-o',bench]
if mode=='bench':
    # Use the exact two Rust bodies in isolation so the compiler sees both sides at -O.
    ref = Path(env['AT_WORLD']).read_text()
    bodies = ref[ref.index('pub fn world_stem'):ref.index('/// Parse an app')]
    harness = work/'bench.rs'
    harness.write_text('mod exact_android_tool {type Result<T>=std::result::Result<T,String>;\n'+bodies+'}\ninclude!('+json.dumps(str(Path('oracle/world.rs').resolve()))+');')
    run(*cmd,harness)
    pairs=[]
    for i in range(6):
        pair={}
        for side in (['rust','k'] if i%2==0 else ['k','rust']):
            p=subprocess.Popen([bench,side],stdout=subprocess.PIPE,text=True)
            line=p.stdout.read()
            _,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert p.returncode==0
            name,n,ns=line.split()
            pair[name]=dict(calls=int(n),ns=int(ns),maxrss=usage.ru_maxrss)
        print(pair,flush=True)
        pairs.append(pair)
    Path('oracle/bench.json').write_text(json.dumps(dict(workload='world_stem',host=platform.platform(),rss_unit='bytes' if sys.platform=='darwin' else 'KiB',pairs=pairs),indent=2)+'\n')
    sys.exit()

cargo=['cargo','build','--offline','--locked','-p','exact-android-tool','--lib','--message-format=json']
artifacts=[json.loads(x) for x in run(*cargo,cwd=tree).splitlines()]
externs={}
for obj in artifacts:
    if obj['reason']!='compiler-artifact': continue
    for f in obj['filenames']:
        if f.endswith(('.rlib','.dylib','.so')):
            cmd+=['-L','dependency='+str(Path(f).parent)]
            if obj['target']['name'] in ('exact_android_tool','sha2','serde_json','serde','toml','ring','tempfile','exact_delivery') and f.endswith('.rlib'):
                externs[obj['target']['name']]=f
for name,path in externs.items(): cmd+=["--extern",name+"="+path]
run(*cmd,'oracle/world.rs')
measured={}
def compare(exe):
    result=subprocess.run([exe],text=True,capture_output=True)
    print(result.stderr,file=sys.stderr,flush=True)
    result.check_returncode()
    for line in result.stderr.splitlines():
        if not line.startswith('COUNT'): continue
        entry=re.fullmatch(r'COUNT (\w+) (\d+)',line)
        assert entry, line
        key,n=entry.groups()
        assert key not in measured and int(n)>=1_000_000,(key,n)
        measured[key]=int(n)
    return result.stdout
actual=compare(bench)
if mode=='harvest':
    vectors.write_text(actual)
assert actual==vectors.read_text(), 'world oracle drift'
parts.prepare(src,work)
if mode=='controls':
    print(negative.controls(work,cmd,run))
    sys.exit()
run(*cmd[:7],'-o',work/'parts' ,*cmd[9:],work/'parts.rs')
cases=compare(work/'parts')
if mode in ('harvest','vectors'): Path('oracle/parts.vec').write_text(cases)
assert cases==Path('oracle/parts.vec').read_text(), 'private oracle drift'
if mode=='vectors': sys.exit()
if mode=='compare':
    print(json.dumps(measured,sort_keys=True))
    sys.exit()
# A silent early return at the Rust boundary has to fail a real comparison.
fault=work/'bypass.rs'
harness=Path('oracle/world.rs').read_text()
adapter=Path('oracle/adapter/world.rs').read_text()
fault.write_text(harness.replace('include!("adapter/world.rs");',adapter.replace(
    'ffi::at_world_stem(package.as_bytes()).unwrap()', '0u64')))
run(*cmd[:7],'-o',work/'bypass',*cmd[9:],fault)
bypass=subprocess.run([work/'bypass'],capture_output=True,text=True)
assert bypass.returncode and 'assertion' in bypass.stderr,bypass.stderr
bypassed=negative.controls(work,cmd,run)
replayed=test(source,work/'suite.lsrk')
wasm=json.loads(run(laser,'build',module,'--release','--lean','--target=wasm32','-o',work/'android.wasm','--json'))
run(laser,'build',work/'suite.lsrk','--release','--lean','--target=wasm32','-o',work/'suite.wasm','--json')
wasm_count=int(run('node','oracle/wasm.js',work/'suite.wasm'))
assert wasm_count==replayed['passed']
seeds=[('world_table.lsrk','first+11','first+10'),
    ('world_table.lsrk','if multiple: status=3','if multiple: status=4'),
    ('verify.lsrk','if directory<32 or directory>data.len','if directory<32 and directory>data.len'),
    ('manifest.lsrk','if counts[j]!=1','if counts[j]==1'),
    ('symbols.lsrk','mask==511','mask==510'),
    ('verify.lsrk','align<16384','align<=16384'),
    ('verify.lsrk','parts[6]=parts[0]-used','parts[6]=0'),
    ("dex.lsrk","if units!=size:","if units==size:"),
    ('game.lsrk','parts[id-1]=size','parts[4]=size'),
    ('dex.lsrk','if not found: return 28','if found: return 28'),
    ('game.lsrk','data.len>=13','data.len>13'),
    ('game.lsrk','data.len-pos>8','data.len-pos>=8'),
    ('hybrid_verify.lsrk','if slots[k]!=0','if slots[k]==0'),
    ('hybrid_verify.lsrk','n<2: return 0','n<3: return 0'),
    ('hybrid_verify.lsrk','state[8]==2','state[8]==1'),
    ('tool.lsrk','measured[i]>ceiling[i]','measured[i]>=ceiling[i]'),
    ('ledger.lsrk','if n!=676','if n==676'),
    ('ledger.lsrk','limits[j]%4096','limits[j]%4095'),
    ('delivery.lsrk','if hello: return 1','if hello: return 0'),
    ('delivery_fixture.lsrk','base_hex_digit(n: v>>4','base_hex_digit(n: v>>3'),
    ('sdk.lsrk','return major>=17','return major>17'),
    ('main.lsrk','b"hello"','b"hell"'),
    ('native_views/libraries.lsrk','or not at_eq','and not at_eq'),
    ('sdk.lsrk','if request==4: return 0','if request==3: return 0'),
    ('main.lsrk','b"bake-vectors"','b"bake-vector"'),
    ('build.lsrk','-Zunstable-options','-Zstable-options'),
    ('activity.lsrk','hello_android','hello_androiD'),
    ('native_views.lsrk','b"ExactModuleRelease_"','b"ExactModuleRelease-"'),
    ('native_views/resources.lsrk','b"resources.arsc"','b"resources.arsd"'),
    ('native_views/protocol.lsrk','if c==36:','if c==35:'),
    ('native_views/libraries.lsrk','if not known: return 1','if not known: return 0'),
    ('native_views/gradle.lsrk','if request==3 and ok','if request==3 and not ok')]
def reject(row):
    f,old,new=row
    print('seed',f,old,flush=True)
    unit=Path(f).read_text().expandtabs(2)
    assert unit.count(old)==1 and source.count(unit.rstrip())==1,(f,old)
    changed=source.replace(unit.rstrip(),unit.rstrip().replace(old,new))
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        try: test(changed,Path(tmp)/'fault.lsrk')
        except Disagreement: return [f,old,new]
        else: raise RuntimeError('survived '+old)
from concurrent.futures import ThreadPoolExecutor
with ThreadPoolExecutor(max_workers=2) as pool:
    mutations=list(pool.map(reject,seeds))
def proof(result):
    return {k:result[k] for k in ('ok','lean_approved','lean_total','checks_emitted','checks_elided')} | {'residual':result['lean_total']-result['lean_approved']}
report=dict(exact3=env['EXACT3_PIN'],compiler=env['K_PIN'],rustc=run('rustc','--version').strip(),host=platform.platform(),
    rung1=dict(audit=audit_counts,command='laser build android.lsrk --release --lean --emit-abi abi --static-lib libandroid.a --json',native=proof(build),wasm32=proof(wasm),wasm_command='laser build android.lsrk --release --lean --target=wasm32 -o android.wasm --json'),
    rung2=dict(command='laser test suite.lsrk --json',oracle=' '.join(cargo),private_vectors=len(cases.splitlines()),generated_iterations=measured,adapter_bypass=dict(rejected=bypassed,entry='world_stem',exit=bypass.returncode),wasm_command='node oracle/wasm.js suite.wasm',world_vectors=len(actual.splitlines()),world_generated=measured["world_stem"],wasm_tests=wasm_count,tests=replayed,refused=mutations),
    rung3=dict(dependent=None,passed=False))
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(report)
def integration(root):
    command=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-android-tool','--','--test-threads=1']
    proc=subprocess.run(command,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    log=proc.stdout
    (work/('reference.log' if root==tree else 'adapter.log')).write_text(log)
    totals=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    errors=[line for line in log.splitlines() if line.startswith(('called `','error:', 'error[','test ')) and ('FAILED' in line or not line.startswith('test '))]
    if not totals or proc.returncode: print(log[-2400:],file=sys.stderr)
    return dict(command=' '.join(command),exit=proc.returncode,counts={k:sum(map(int,c)) for k,c in zip(('passed','failed','ignored'),zip(*totals))},errors=errors)
if mode in ('check','harvest'):
    r=report['rung3']
    r['reference']=integration(tree)
    r['mixed_adapter']=integration(overlay.stage(tree,work))
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(r)
    if r['reference']['exit'] or r['mixed_adapter']['exit']: sys.exit(1)
