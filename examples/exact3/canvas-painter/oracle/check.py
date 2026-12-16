import sys,os,json,re,platform,subprocess,hashlib,gzip,csv
from pathlib import Path
s=Path(os.environ["S"]).resolve()
r=Path(os.environ.get("R",s/"unused"))
laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
e=dict(host=platform.platform(),runs=[])
def norm(text):
    for key,value in [(laser,"$LASER"),(s,"$S"),(target,"$CARGO_TARGET_DIR"),(r,"$RUST_TREE"),(Path.cwd(),"$CRATE")]:
        text=text.replace(str(key),value)
    if os.environ.get("KPORT"):
        text=text.replace(os.environ["KPORT"],"$KPORT")
    return text
def run(*args,reject=False,cwd=None):
    cmd=list(map(str,args))
    p=subprocess.run(cmd,text=True,capture_output=True,cwd=cwd)
    name=norm(" ".join(cmd))
    e["runs"].append(dict(command=name,exit=p.returncode,cwd=norm(str(cwd or Path.cwd()))))
    if (p.returncode!=0)!=reject or (reject and 'FAIL' not in p.stdout+p.stderr):
        sys.exit(name+'\n'+p.stdout[-1500:]+p.stderr[-2500:])
    if reject and cmd[-1].startswith("replace_"):
        assert "FAIL ignored K result" in p.stderr, (cmd,p.stderr)
    return p.stdout+p.stderr if cmd[0]==laser else p.stdout

from vectors import join, files, inks, diagnostics, growth

def pin(env):
    value=run("printenv",env).strip()
    assert re.fullmatch(r'[0-9a-f]{40}',value),value
    return value

def compare(file,data):
    (s/file).write_bytes(data)
    assert Path("oracle",file).read_bytes()==data, f"Rust changed {file}, inspect the scratch copy"

def build(name,src):
    path=s/(name+'.lsrk')
    path.write_text(src)
    v=run(laser,'verify',path,'--lean')
    a,n=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',v).groups())
    e.setdefault('rung1',{})[name]=dict(approved=a,residual=n-a)
    run(laser,'build',path,'--lean','--release','--emit-abi',s/'abi','--static-lib',s/('lib'+name+'.a'))
def test_result(name,src,reject):
    path=s/(name+'.lsrk')
    path.write_text(src)
    args=[laser,"test",str(path),"--json","--native-timeout-ms","3600000"]
    p=subprocess.run(args,text=True,capture_output=True)
    name=norm(" ".join(args))
    if p.returncode!=int(reject):
        sys.exit(name+'\n'+p.stdout[-1800:]+p.stderr[-1600:])
    report=json.loads(p.stdout)
    assert report["test_report_version"]==2 and report["entry_errors"]==0,report
    entry,=report["entries"]
    assert entry["path"]==str(path) and entry["status"]=="complete" and entry["error"] is None,entry
    assert report["ok"] is (not reject) and not entry["fuel_exhausted"],report
    assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    tests=entry["tests"]
    expected=re.findall(r"^pub fn (test_cp_\w+)\(",src,re.M)
    assert expected and sorted(t["name"] for t in tests)==sorted(expected)
    passed=sum(t["status"]=="passed" for t in tests)
    failed=sum(t["status"]=="failed" for t in tests)
    assert passed==report["passed"] and failed==report["failed"]==len(tests)-passed
    assert (failed>0)==reject,report
    print(path.name,passed,'/',len(tests),'passed on',len(report["arms"]),'arms',flush=True)
    return dict(command=name,exit=p.returncode,cwd=norm(str(Path.cwd())),arms=len(report["arms"]),
                passed=passed,total=len(tests),expect_failure=reject)

def test(name,src,reject=False):
    e["runs"].append(test_result(name,src,reject))
def verify_base():
    snapshots=Path("../base/snapshot")
    latest=max(d for d in snapshots.iterdir() if d.is_dir() and d.name.isdecimal())
    verified={}
    vendor=Path("vendor/base")
    for path in sorted(vendor.rglob("*")):
        if not path.is_file(): continue
        _,*parts=path.relative_to(vendor).parts
        shared=latest.joinpath(*parts)
        if not shared.is_file() or shared.read_bytes()!=path.read_bytes():
            sys.exit(f"{path} differs from published {shared}")
        print(path,"matches base snapshot",latest.name,flush=True)
        verified[str(path)]=latest.name
    assert verified
    return verified

e["base"]=verify_base()
solid=join('vendor/gpu/painter/destination solid')
build('solid',solid)
engine=join(files)
build('engine',engine)
if sys.argv[1:]==['build']:
    print(e["rung1"])
    sys.exit(0)
import sweep
e['compiler']=pin('K_PIN')
e['gradient_sweep']=sweep.verify(e['compiler'])
e['rust']=pin('EXACT3_PIN')
e['compiler_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
e['rustc']=run('rustc','--version').strip()
assert e['rustc'].startswith('rustc 1.100.1 '),e['rustc']
if not sys.argv[1:]:
    rows=list(csv.DictReader(Path('coverage.csv').read_text().splitlines()))
    sources={str(f.relative_to(r)) for tree in ('src','tests')
             for f in (r/'canvas-painter'/tree).rglob('*.rs')}
    assert len(rows)==len(sources) and {row['rust_path'] for row in rows}==sources
    e['coverage']={}
    for row in rows:
        n=(r/row['rust_path']).read_bytes().count(b'\n')
        assert n==int(row['rust_lines']),row
        assert row['kind']!='test' or row['status']=='replayed',row
        assert all(Path(path).is_file() for path in row['k_paths'].split()),row
        counts=e['coverage'].setdefault(row['status'],dict(files=0,lines=0))
        counts['files']+=1
        counts['lines']+=n
import audit
reference=r if sys.argv[1:]==['bench'] else audit.reference(s,r)
artifacts=run('cargo','build','--offline','--locked','--release','-p','exact-canvas-painter','-p','exact-canvas-painter-dash','--message-format=json',cwd=reference)
libs={}
for row in map(json.loads,artifacts.splitlines()):
    for f in row.get('filenames',[]):
        if f.endswith('.rlib'): libs[row['target']['name']]=Path(f)
flags=['--edition=2024','-O','-Cpanic=abort','-L',s]
for name,f in libs.items(): flags+=['-L','dependency='+str(f.parent),'--extern',name+'='+str(f)]
adapter_flags=flags.copy()
flags+=['-lstatic=solid']
if sys.argv[1:]==['bench']:
    body=(r/'canvas-painter/src/translate.rs').read_text()
    (s/'reference.rs').write_text(body[body.index("pub(crate) fn solid("):body.index("/// Clears ignore")])
    run("rustc","oracle/bench.rs",*flags,"-o",s/"bench")
    data=run(s/"bench")
    (s/"bench.csv").write_text(data)
    print(data)
    sys.exit()
audit.math(s,run,e)
audit.probes(s,adapter_flags,run,e)
test('float_regression',Path('oracle/f32.lsrk').read_text())
run('rustc','oracle/main.rs' ,*flags,'-o',s/'vectors')
data=run(s/'vectors')
compare('solid.txt',data.encode())
tests=inks(data)
test('solid_cases',solid+tests)
seeds=[('byte<255','byte<254'),('c*a+128','c*a+1'),('op!=16','op!=15'),('op<22','op<23')]
for i,(src,dst) in enumerate(seeds):
    assert solid.count(src)==1
    test('seed'+str(i),solid.replace(src,dst)+tests,True)
e['rung2']=dict(float_regression=next(row['passed'] for row in e['runs'] if 'float_regression.lsrk' in row['command']),solid=len(data.splitlines()),mutations=len(seeds),arms=min(row["arms"] for row in e["runs"] if "arms" in row))
import harvest, replay, integrate, limits
run("rustc","oracle/scenes.rs",*flags,"-o",s/"scenes")
os.environ['CP_TRACE']=str(s/'scenes.bin')
(s/'scenes.bin').unlink(missing_ok=True)
run(s/'scenes')
compare('scenes.bin',(s/'scenes.bin').read_bytes())
del os.environ["CP_TRACE"]
vectors=hashlib.sha256(gzip.decompress(Path('oracle/callbacks.gz').read_bytes())).hexdigest()
tests=replay.cases()
test("replay",engine+Path("oracle/replay.lsrk").read_text()+"".join(tests))
e["rung2"]["sessions"]=len(tests)
e["rung2"]["callbacks"]=sum(t.count("if not cp_replay(") for t in tests)

private=re.split(r'(?=pub fn test_cp_)',Path('oracle/private.lsrk').read_text())[1:]
edges=Path('oracle/edges.lsrk').read_text()+diagnostics()+''.join(growth())
test('private',engine+'\n'.join(private)+edges)
e['rung2']['edges']=edges.count('pub fn test_cp_')
e["rung2"]["private"]=len(private)
limit_digest=hashlib.sha256(gzip.decompress(Path('oracle/limits.gz').read_bytes())).hexdigest()
groups=limits.replay()
test('boundary',engine+Path('oracle/limits.lsrk').read_text()+''.join(groups))
e["rung2"]["boundary_groups"]=len(groups)
# Compile independent faults concurrently when requested. Each invocation
# has a distinct path and the evidence keeps the order of mutations.tsv.
from concurrent.futures import ThreadPoolExecutor
faults=[]
e["rung2"]["mutations"]+=replay.mutations(engine,tests+private+groups,
    lambda name,src,reject: faults.append((name,src,reject)))
with ThreadPoolExecutor(max_workers=min(2,int(os.environ.get('CP_TEST_JOBS','1')))) as pool:
    e["runs"].extend(pool.map(lambda args:test_result(*args),faults))
integrate.integration(s,r,run,e)
harvest.harvest(s,r,run,e)
assert vectors==e["trace"]["sha256"], "Rust vectors changed. Inspect the differences and re-run."
limits.probe(s,r,run,e)
assert limit_digest==e["boundaries"]["sha256"], "Rust boundary vectors changed"
link=s/'link'
link.mkdir(exist_ok=True)
host=re.search(r"host: (.*)",run("rustc","-vV")).group(1)
tool=Path(run('rustc','--print','sysroot').strip())/'lib/rustlib'/host/'bin/rust-lld'
ld=link/'wasm-ld-21'
ld.unlink(missing_ok=True)
ld.symlink_to(tool)
os.environ['PATH']=str(link)+':'+os.environ['PATH']
for name in ['solid','engine']:
    cmd=[laser,'build',str(s/(name+'.lsrk')),'--lean','--release','--target=wasm32','-o',str(s/(name+'.wasm'))]
    if name=='engine':
        # Export every painter entry. Leave uncalled dependency APIs private.
        header=(s/'abi/engine.h').read_text()
        entries=re.findall(r'\b(laser_cp_\w+)\(',header)
        assert entries and len(entries)==len(set(entries))
        for symbol in ['__heap_base',*entries]: cmd+=['--wasm-export',symbol]
    run(*cmd)
    result=e['wasm_'+name]=dict(e['runs'][-1])
    if name=='solid':
        run('node','oracle/wasm.js')
        result['vectors']=len(data.splitlines())
    else:
        result['exports']=len(entries)
        result['vectors']=int(run('node','oracle/engine.js'))
        assert result['vectors']>0
    print('wasm32',name,result['vectors'],'vectors passed',flush=True)
(s/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
print('Evidence written to',s/'evidence.json')
