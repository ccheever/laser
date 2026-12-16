"""Rebuild the K, compare it with the unmodified Rust, then run the Rust
suites through the adapter. Tools and trees come from the environment:
LASER, K_PIN, RUST_TREE, CARGO_TARGET_DIR (and LASER_CACHE_DIR for the
compiler). Every count in evidence.json is read from this run.

Stages, in order (any failure exits nonzero and keeps its output):
  1. vendored files equal their owners; vendored base equals the newest
     published snapshot (R13); the debug-escape table equals this rustc (R7)
  2. K verified with Lean on native64 and wasm32, release build
  3. stock Rust tests; vectors harvested from stock Rust equal the committed
     ones; K replays them natively, on wasm32 and under `laser test`, with
     every workspace size, and refuses the seeded mutations
  4. generated differential, a million inputs per entry (R11, R12)
  5. the Rust suites through the adapter, and the public adapter comparison
  6. the same with K skipped by the adapter, which must fail (R9)
"""
import filecmp,hashlib,json,os,platform,re,shlex,shutil,subprocess,sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parent))
from join import join
root=Path.cwd()
p=root.name
prefix={'certify':'cc','validate':'vl'}[p]
exact3=root.parents[1]
def need(name):
    value=os.environ.get(name)
    if not value:sys.exit(f'Set {name}; see README.md')
    return value
tree=Path(need('RUST_TREE'))
target=Path(need('CARGO_TARGET_DIR'))
laser=need('LASER')
pin=need('K_PIN')
d=target/('port-'+p)
d.mkdir(parents=True,exist_ok=True)
bench=sys.argv[1:]==['bench']
fuzz_total=int(os.environ.get('PORT_FUZZ_INPUTS','1000000'))
fuzz_shards=max(1,min(4,int(os.environ.get('PORT_FUZZ_SHARDS','4'))))
def identify(*args):
    try:return subprocess.check_output(args,text=True,stderr=subprocess.DEVNULL).strip()
    except (OSError,subprocess.CalledProcessError):return None

compiler_root=Path(laser).resolve().parent
binary_commit=identify('git','-C',str(compiler_root),'rev-parse','HEAD')
report=dict(host=platform.platform(),compiler=pin,compiler_binary_commit=binary_commit,
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
    rust=os.environ.get('EXACT3_PIN'),rustc=identify('rustc','--version'),
    cargo=identify('cargo','--version'),complete=False,
    rungs={str(i):dict(commands=[]) for i in range(1,4)})
one,two,three=report['rungs'].values()
def save():
    if not bench:(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
def fail(msg):
    report['failure']=msg[-2000:]
    save()
    sys.exit(msg)
if binary_commit and binary_commit!=pin:
    fail(f'$LASER is built from {binary_commit}, but K_PIN is {pin}')
def scrub(text):
    for value,name in [(laser,'$LASER'),(str(root),'$PORT'),(str(d),'$BUILD'),(str(target),'$TARGET'),(str(tree),'$RUST_TREE')]:
        text=text.replace(value,name)
    return text
def run(stage,*cmd,cwd=d,log=None,allow=False,env=None,merge=True):
    cmd=list(map(str,cmd))
    command=scrub(shlex.join(cmd))
    print(command,flush=True)
    r=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT if merge else subprocess.PIPE,text=True,env=env)
    item=dict(command=command,status=r.returncode)
    if log:(d/log).write_text(r.stdout)
    stage['commands'].append(item)
    if r.returncode and not allow:
        item['error']=scrub((r.stdout+(r.stderr or ''))[-1300:])
        fail(item['error'])
    return r
def stats(msg):
    totals=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',msg)
    return dict(passed=sum(int(x) for x,y,z in totals),failed=sum(int(y) for x,y,z in totals),
        ignored=sum(int(z) for x,y,z in totals),failures=re.findall(r'^test (.*?) \.\.\. FAILED$',msg,re.M))

# 1. Vendored copies. Base files equal the newest published snapshot; every
# other vendored file equals the file its owner port publishes.
snapshots=sorted(x for x in (exact3/'base'/'snapshot').iterdir() if x.is_dir())
vendored={}
for f in sorted((root/'vendor').rglob('*.lsrk')):
    rel=f.relative_to(root/'vendor')
    if rel.parts[0]=='base':
        equal=[s.name for s in snapshots if (s/rel.name).is_file() and filecmp.cmp(s/rel.name,f,shallow=False)]
        vendored[str(rel)]='snapshot '+(','.join(equal) or 'none')
        print(f'vendor/{rel} equals snapshot {",".join(equal) or "none"}')
        if snapshots[-1].name not in equal:
            fail(f'vendor/{rel} is not snapshot {snapshots[-1].name} of examples/exact3/base')
        continue
    owner,rest=rel.parts[0],Path(*rel.parts[1:])
    candidates=[exact3/'contract'/owner/rest,exact3/'contract'/owner/'lex'/rest,exact3/owner/rest,exact3/owner/'code'/rest]
    hit=next((c for c in candidates if c.is_file() and filecmp.cmp(c,f,shallow=False)),None)
    if hit is None:fail(f'vendor/{rel} equals no published file of its owner {owner}')
    vendored[str(rel)]=str(hit.relative_to(exact3))
one['vendored']=vendored
tmp=Path(os.environ.get('TMPDIR',str(target/'tmp')))
run(one,'rustc','--edition','2021',root/'oracle/debug_table.rs','-o',d/'debug_table',cwd=root)
run(one,d/'debug_table')
one['debug_escape_table']='equal to this rustc for every scalar value'

# 2. K.
files=(root/'sources.txt').read_text().split()
src=join(root)
symbols=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',src,re.M)
duplicates=sorted({s for s in symbols if symbols.count(s)>1})
if duplicates:fail(f'duplicate K symbols {duplicates}')
lib=prefix+'.lsrk'
(d/lib).write_text(src)
one['source_sha256']=hashlib.sha256(src.encode()).hexdigest()
for arch in ['native64','wasm32']:
    if bench:break
    msg=run(one,laser,'verify',lib,'--lean','--target='+arch,log=arch+'.log').stdout
    passed,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',msg).groups())
    one[arch]=dict(approved=passed,residual=total-passed)
run(one,laser,'build',lib,'--release','--lean','--target=native64','--emit-abi','.','--static-lib','lib'+prefix+'.a',log='native.log')
save()

# 3. The stock Rust tree, synchronized file by file so cargo keeps its
# fingerprints, with the oracle examples added.
stock=d/'stock'
def sync(src_dir,dst_dir):
    for dirpath,dirnames,filenames in os.walk(src_dir):
        dirnames[:]=[x for x in dirnames if x not in ('target','.git')]
        rel=Path(dirpath).relative_to(src_dir)
        (dst_dir/rel).mkdir(parents=True,exist_ok=True)
        for name in filenames:
            a,b=Path(dirpath)/name,dst_dir/rel/name
            if os.path.islink(a):
                if not os.path.islink(b) or os.readlink(a)!=os.readlink(b):
                    if b.exists() or os.path.islink(b):b.unlink()
                    os.symlink(os.readlink(a),b)
            elif not b.is_file() or not filecmp.cmp(a,b,shallow=False):
                shutil.copy2(a,b)
sync(tree,stock)
crate=stock/'contract'/p
examples=crate/'examples'
if examples.exists():shutil.rmtree(examples)
examples.mkdir()
test=next((tree/'contract'/p/'tests').glob('*.rs')).read_text()
manifest=(tree/'contract'/p/'Cargo.toml').read_text()
lock=(tree/'Cargo.lock').read_text()
def add_lock_dependency(lock,package,dependency):
    start=lock.index(f'name = "{package}"')
    deps=lock.index('dependencies = [',start)
    end=lock.index(']',deps)
    names=re.findall(r'"([^"]+)"',lock[deps:end])+[dependency]
    body=''.join(f' "{n}",\n' for n in sorted(set(names)))
    return lock[:deps]+'dependencies = [\n'+body+lock[end:]
if p=='validate':
    (examples/'fixture.inc').write_text(test.split('#[test]')[0].replace('//!','//'))
    # The generated differential compiles programs with the real compiler.
    (crate/'Cargo.toml').write_text(manifest+'\n[dev-dependencies]\ncontract = { path = "../cli" }\n')
    (stock/'Cargo.lock').write_text(add_lock_dependency(lock,'contract-validate','contract'))
else:
    for i,fixture in enumerate(re.findall(r'r#"(.*?)"#;',test,re.S)):
        (examples/f'fixture{i}.txt').write_text(fixture)
    (examples/'bogus.inc').write_text('{'+test.split('let bogus = ')[1].split('let err =')[0].strip().rstrip(';')+'}')
    (crate/'Cargo.toml').write_text(manifest+'\n[dev-dependencies]\nserde_json="1"\n')
    (stock/'Cargo.lock').write_text(add_lock_dependency(lock,'contract-certify','serde_json'))
if bench:
    run(three,'python3',root/'oracle/adapter/run.py','prepare')
    for kind,workspace in [('rust',stock),('k',d/'integration')]:
        path=workspace/'contract'/p/'examples'
        path.mkdir(exist_ok=True)
        for f in examples.glob('fixture*'):
            if path!=examples:shutil.copy(f,path)
        shutil.copy(root/'oracle/bench.rs',path/'timing.rs')
        run(two,'cargo','build','--release','--offline','--locked','-p','contract-'+p,'--example','timing',cwd=workspace)
        shutil.copy(target/'release/examples/timing',d/kind)
    rows=['round,arm,elapsed_ns,peak_rss_kib']
    answer=None
    for i in range(7):
        for kind in (['rust','k'] if i%2==0 else ['k','rust']):
            msg=run(two,'time','-f','%M','./'+kind).stdout.splitlines()
            if answer is None:answer=msg[0]
            assert answer==msg[0]
            rows.append(f'{i},{kind},{msg[-2]},{msg[-1]}')
    print('\n'.join(rows))
    (root/'oracle/bench.csv').write_text('\n'.join(rows)+'\n')
    sys.exit(0)
shutil.copy(root/'oracle/main.rs',examples/'harvest.rs')
shutil.copy(root/'oracle/fuzz.rs',examples/'fuzz.rs')
shutil.copy(root/'oracle/adapter/project.rs',examples/'project.inc')
two['reference']=stats(run(two,'cargo','test','--offline','--locked','-p','contract-'+p,'--tests',cwd=stock,log='original.log').stdout)
run(two,'cargo','build','--offline','--locked','-p','contract-'+p,'--example','harvest','--example','fuzz',cwd=stock)
# Panics the harvest catches print on stderr; only stdout holds vectors.
v=run(two,target/'debug/examples/harvest',log='vectors.txt',merge=False).stdout
committed=(root/'oracle/vectors.txt').read_text()
two['vectors_sha256']=hashlib.sha256(v.encode()).hexdigest()
if v!=committed:
    got,want=v.splitlines(),committed.splitlines()
    differ=[i for i in range(max(len(got),len(want))) if i>=len(got) or i>=len(want) or got[i]!=want[i]]
    fail(f'stock Rust now gives {len(got)} vectors; {len(differ)} differ from oracle/vectors.txt, first at line {differ[0]+1}')
n=len(v.splitlines())
run(one,laser,'build',lib,'--target=wasm32','--release','--lean','-o',prefix+'.wasm',log='wasm.log')
run(two,'node',root/'oracle/wasm.js',prefix)
two['wasm']=n
save()
run(two,'python3',root/'oracle/replay.py',prefix)
private=root/'oracle/private.lsrk'
test_count=n+src.count('pub fn test_')
if private.exists():
    with (d/'vectors.lsrk').open('a') as out:
        out.write('\n'+private.read_text().expandtabs(2))
    test_count+=private.read_text().count('pub fn test_')
# Compiler update 7: exit status 0 and `ok` are both required, an entry
# error leaves `failed` at 0, and the one entry must be complete.
msg=run(two,laser,'test','vectors.lsrk','--target=native64','--json','--native-timeout-ms','3600000',log='test.log',merge=False).stdout
try:tested=json.loads(msg)
except ValueError:fail('laser test --json printed no report:\n'+msg[-1500:])
entries=tested.get('entries') or []
names=[t.get('status') for e in entries for t in e.get('tests',[])]
if not (tested.get('ok') is True and not tested.get('entry_errors') and tested.get('failed')==0
        and len(entries)==1 and Path(entries[0].get('path','')).name=='vectors.lsrk'
        and entries[0].get('status')=='complete' and names==['passed']*test_count
        and tested.get('passed')==test_count):
    fail(f'laser test did not pass {test_count}/{test_count}:\n'+msg[-1500:])
two['three_arm_vectors']=n
two['tests']=f"laser test vectors.lsrk: {tested['passed']}/{test_count} passed in arms {'/'.join(tested.get('arms',[]))}, entry complete, test_report_version {tested.get('test_report_version')}"
save()
msg=run(two,'python3',root/'oracle/replay.py',prefix,root/'oracle/seeds.json',log='mutations.log').stdout
two['native']=n
two['workspace_probes']=n*10
# Each vector also answers at its pinned smallest workspace (oracle/workspace.txt).
two['workspace_minima']=n
two['mutations']=msg.splitlines()[1:]
if len(two['mutations'])!=len(json.loads((root/'oracle/seeds.json').read_text())):fail('seeded mutations: '+msg[-1500:])
save()

# 4. Generated differential: stock Rust (dev profile, so overflow checks
# panic as under cargo test) against K loaded as a shared library.
run(two,'clang','-O2','-ffp-contract=off','-shared','-fPIC',prefix+'.c','-o','fuzz.so')
binary=target/'debug/examples/fuzz'
shutil.copy(binary,d/'differential')
share=-(-fuzz_total//fuzz_shards)
def shard(i):
    seed=0x5eed_0000_0000_0000+i
    cmd=[str(d/'differential'),str(d/'fuzz.so'),str(share),str(seed)]
    r=subprocess.run(cmd,cwd=d,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    return seed,r
with ThreadPoolExecutor(fuzz_shards) as pool:
    results=list(pool.map(shard,range(fuzz_shards)))
entries={}
fuzz=dict(command=scrub(f'{d}/differential {d}/fuzz.so {share} SEED'),shards=[])
for seed,r in results:
    last=r.stdout.strip().splitlines()[-1] if r.stdout.strip() else ''
    fuzz['shards'].append(dict(seed=seed,status=r.returncode,summary=last))
    if r.returncode or not last.endswith('0 differences'):
        two['fuzz']=fuzz
        fail(f'generated differential, seed {seed}:\n'+r.stdout[-3000:])
    for count,name in re.findall(r'(\d+) (plans|property certifications|requires_discharged|certificate documents|linear systems)',last):
        entries[name]=entries.get(name,0)+int(count)
fuzz['inputs_per_entry']=entries
two['fuzz']=fuzz
save()
if not entries or min(entries.values())<fuzz_total:fail(f'generated inputs per entry {entries} below {fuzz_total}')

# 5. The Rust suites through the adapter, with a stock control on failure.
for variant in ['adapter','stock']:
    r=run(three,'python3',root/'oracle/adapter/run.py',variant,log=variant+'.log',allow=True)
    before,_,after=r.stdout.partition('cargo test --no-fail-fast -p exact-session-verify')
    result=stats(after)
    if variant=='adapter':three['crate']=stats(before)
    if variant=='adapter' and 'public vectors via Rust adapter' in before:
        three['public_vectors']=int(re.search(r'(\d+) public vectors via Rust adapter',before).group(1))
    three[variant]=result
    three[variant]['cargo_commands']=re.findall('^cargo .+$',r.stdout,re.M)
    if r.returncode:
        result['diagnostics']=[scrub(m[:1500]) for m in re.findall(r"thread '[^\n]+panicked at .*?(?=\n\n|\nfailures:)",r.stdout,re.S)]
        if not result['failed']:result['error']=scrub(r.stdout[-1500:])
    print(variant,result['passed'],result['failed'],result['ignored'])
    save()
    if not r.returncode or variant=='stock':break
three['passed_all']=three['commands'][0]['status']==0 and three['adapter']['passed']>0

# 6. K skipped: the binding returns a plausible answer without calling K.
# Every public request op must then differ from Rust somewhere.
r=run(three,'python3',root/'oracle/adapter/run.py','poison',log='poison.log',allow=True)
poisoned=stats(r.stdout)
poisoned['status']=r.returncode
poisoned['public_vectors_differing']=re.findall(r'K skipped, request op (\d+): (\d+) of (\d+) public vectors differ',r.stdout)
three['k_skipped']=poisoned
run(three,'python3',root/'oracle/adapter/run.py','prepare')
save()
if r.returncode or not poisoned['public_vectors_differing']:fail('with K skipped the check still passes for some entry (R9):\n'+r.stdout[-1500:])
report['complete']=three['passed_all'] and fuzz_total>=1000000
if fuzz_total<1000000:
    save()
    sys.exit(f'PORT_FUZZ_INPUTS={fuzz_total} is below a million inputs per entry (R11); not a full check')
save()
if not three['passed_all']:sys.exit('Dependent suite failed. See evidence.json for the failures and stock control.')
