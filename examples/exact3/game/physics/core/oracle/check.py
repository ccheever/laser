"""Rebuild from the lane pin. Only scratch files participate in the overlay."""
import hashlib,json,os,platform,re,shlex,subprocess,sys
from pathlib import Path
here=Path.cwd()
s=Path(os.environ["S"])
def compiler_pin():
    revision=os.getenv('K_PIN') or os.environ['LASER_PIN']
    if os.getenv("KPORT"):
        pin=Path(os.environ["KPORT"])/"compiler-pin"
        if pin.is_file():assert revision==pin.read_text().strip(),"compiler changed during check"
    return revision
laser=os.environ["LASER"]
e=dict(laser=compiler_pin(),host=platform.platform(),commands=[])
def run(*args,cwd=s,negative=False):
    cmd=shlex.join(list(map(str,args)))
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    e["commands"].append(dict(command=cmd,exit=result.returncode,cwd=str(cwd)))
    if result.returncode and not negative:
        print(cmd,result.stdout[:2400],result.stdout[-600:])
        raise SystemExit(result.returncode)
    return result.stdout
def cargo_artifacts(release,target=None):
    args=['cargo','build','--offline','--locked','--message-format=json']
    if release:args.append('--release')
    if target:args+=['--target',target]
    names=['exact_game_'+d for d in ('physics_core','math','core','data')]
    for name in names:args.extend(['-p',name.replace('_','-')])
    out=run(*args,cwd=game)
    libs={}
    paths=set()
    for line in out.splitlines():
        if not line.startswith("{"):continue
        msg=json.loads(line)
        if msg['reason']!='compiler-artifact':continue
        for f in msg['filenames']:
            path=Path(f)
            if path.suffix in ('.rlib','.dylib','.so'):paths.add(path.parent)
            name=msg['target']['name']
            if name in names and path.suffix=='.rlib':libs[name]=path
    assert set(libs)==set(names),libs
    return libs,paths

def compile_rs(name,link=False):
    args=["rustc","--edition=2021","-O","-Coverflow-checks=yes",here/f"oracle/{name}.rs","-o",s/name]
    for path in sorted(paths):args+=["-L","dependency="+str(path)]
    for dep,path in sorted(libs.items()):args+=["--extern",f"{dep}={path}"]
    if link:args+=["-Clink-arg="+str(s/"pc.o")]
    run(*args,cwd=game)

from join import join,reachable,ieee_ties,WASM_TARGET
native=run('clang','-dumpmachine').strip()
body=join(target=native)
wasm=join(target=WASM_TARGET)
(s/'pc_wasm.lsrk').write_text(wasm)
e['targets']={t:dict(ieee_ties=ieee_ties(t),source_sha256=hashlib.sha256(code.encode()).hexdigest())
              for t,code in [(native,body),(WASM_TARGET,wasm)]}
(s/"pc.lsrk").write_text(body)
e["source_sha256"]=hashlib.sha256(body.encode()).hexdigest()
for arch in ["native64","wasm32"]:
    source="pc_wasm.lsrk" if arch=="wasm32" else "pc.lsrk"
    report=json.loads(run(laser,"verify",source,"--lean","--target="+arch,"--json"))
    assert report["ok"] and report["lean_certify_ok"],report["certification_errors"][:4]
    e[arch]={k:report[k] for k in ("lean_total_sites","lean_approved_sites")}
    e[arch]["residual"]=report["lean_total_sites"]-report["lean_approved_sites"]
    print(arch,e[arch],flush=True)
run(laser,"build","pc.lsrk","--release","--lean","--target=native64","--emit-abi","abi")
run("clang","-O3","-std=c11","-ffp-contract=off","-c","abi/pc.c","-o","pc.o")
run(laser,"build","pc_wasm.lsrk","--release","--lean","--target=wasm32","--wasm-ld-arg","-zstack-size=1048576","-o","pc.wasm")
e["wasm_sha256"]=hashlib.sha256((s/"pc.wasm").read_bytes()).hexdigest()
if sys.argv[1:]==["k-only"]:
    assert compiler_pin()==e['laser']
    Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
    sys.exit()
game=Path(os.environ["RUST_TREE"])/"game"
e['rust']=os.environ.get("EXACT3_PIN") or run("git","rev-parse","HEAD",cwd=game).strip()
e['rustc']=run("rustc","--version").strip()
assert e['rustc'].startswith("rustc 1.100.1 "),e['rustc']
bench=sys.argv[1:]==["bench"]
if bench:os.environ['CARGO_PROFILE_RELEASE_LTO']='false'
libs,paths=cargo_artifacts(bench)
if bench:
    compile_rs("bench",True)
    # getrusage(RUSAGE_CHILDREN) in a fresh process includes the benchmark alone.
    samples=run(sys.executable,here/"oracle/measure.py",s/"bench")
    print(samples)
    Path("oracle/bench.txt").write_text(samples)
    sys.exit()
def compare_wasm():
    target_libs,target_paths=cargo_artifacts(False,WASM_TARGET)
    args=['rustc','--edition=2021','--crate-type=cdylib','-O','--target='+WASM_TARGET,
          here/'oracle/target.rs','-o',s/'stock.wasm']
    for path in sorted(target_paths):args+=['-L','dependency='+str(path)]
    for dep in ('exact_game_math','exact_game_physics_core'):
        args+=['--extern',f'{dep}={target_libs[dep]}']
    run(*args,cwd=game)
    result=json.loads(run('node',here/'oracle/target.mjs','pc.wasm'))
    result['stock_sha256']=hashlib.sha256((s/'stock.wasm').read_bytes()).hexdigest()
    result['vectors_sha256']=hashlib.sha256(Path('oracle/target-vectors.json').read_bytes()).hexdigest()
    print('Rust vs K wasm32',result,flush=True)
    return result
e['wasm_differential']=compare_wasm()
baseline=run("cargo","test","--offline","--locked","-p","exact-game-physics-core",cwd=game)
e["stock_core_passed"]=sum(map(int,re.findall(r"test result: ok. (\d+) passed",baseline)))
assert e["stock_core_passed"] and "FAILED" not in baseline
e['base_snapshot']=Path('vendor/base/SNAPSHOT').read_text().strip()
(s/'text.lsrk').write_bytes(Path('vendor/base/text.lsrk').read_bytes())
run(laser,'build','text.lsrk','--release','--lean','--target=native64','--emit-abi','textabi')
run('clang','-O3','-ffp-contract=off','-std=c11','-c','textabi/text.c','-o','text.o')
run('rustc','--edition=2021','-O',here/'oracle/unicode.rs','-Clink-arg=text.o','-o','unicode',cwd=s)
e['case_mappings']=int(run(s/'unicode'))
assert e['case_mappings']==2*(0x110000-0x800)
compile_rs('edges',True)
sequences,panics,requests,accepted,quats=map(int,run(s/'edges').split())
assert sequences==20000 and requests==1000000 and 0<accepted<requests and quats==13**4
e['edges']=dict(batch_sequences=sequences,panics=panics,requests=requests,accepted=accepted,quaternions=quats)
print(e['case_mappings'],'case mappings',e['edges'],flush=True)
from regressions import regressions
e["audit_regressions"]=regressions(run,s)
print(len(e["audit_regressions"]),"audit faults rejected",flush=True)
compile_rs("decoder",True)
lines=run(s/"decoder").splitlines()
counts={k:json.loads(v) for k,v in (line.split(' ',1) for line in lines[1:])}
assert set(counts)=={"saved","owed","impacts",*("row-"+str(i) for i in range(33))}
assert all(sum(v)>=1_000_000 for v in counts.values())
e["decoder"]=dict(seed=int(lines[0].split()[1]),outcomes=counts,inputs=sum(map(sum,counts.values())))
print(e["decoder"]["inputs"],"generated decoder results",flush=True)
tests=game/"physics/core/tests"
from harvest import cases
cases(tests,s)
compile_rs("vectors")
result=run(s/"vectors")
vectors=[v for v in result.splitlines() if v.startswith("pc_")]
assert vectors
assert Path("oracle/shapes.lsrk").read_bytes()==(s/"shapes.lsrk").read_bytes()
assert vectors==Path("oracle/vectors.txt").read_text().splitlines(),"Rust vectors differ from the committed corpus"
e["vectors"]=len(vectors)
from collections import Counter
e["by_function"]=dict(Counter(v.split('(')[0] for v in vectors))
def make_suite(rows):
    suite=(s/"shapes.lsrk").read_text()+Path("oracle/replay.lsrk").read_text()
    for i,v in enumerate(rows):
        suite+=f"\npub fn test_pc_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {v}\n"
    suite+="\n@export_abi\npub fn pc_replay() -> u32:\n\tfacets no_gc, fuel\n"
    for i in range(len(rows)):suite+=f"\tif not test_pc_{i}(): return {i+1}\n"
    return suite+"\treturn 0\n"
from record import completed,record
def test(code,rows,negative=False):
    program=code+"\n"+make_suite(rows)
    if negative: program=reachable(program,["test_pc_"+str(i)+"()" for i in range(len(rows))])
    (s/"suite.lsrk").write_text(program)
    r=run(laser,"test","suite.lsrk","--target=native64","--json",negative=negative)
    try:result=json.loads(r)
    except ValueError:print(r[:800]);raise
    assert e['commands'][-1]['exit']==int(negative)
    completed(result,'suite.lsrk',len(rows),negative)
    return result
r=test(body,vectors)
assert r["passed"]==len(vectors),r
e["three_arm_passed"]=r["passed"]
print(r,flush=True)
(s/'suite_wasm.lsrk').write_text(wasm+'\n'+make_suite(vectors))
run(laser,"build","suite_wasm.lsrk","--target=wasm32","--release","--lean","--wasm-ld-arg","-zstack-size=1048576","-o","suite.wasm")
run("node",here/"oracle/wasm.mjs")
e["wasm_passed"]=len(vectors)
e["mutations"]=[]
for line in Path("oracle/mutations.tsv").read_text().splitlines():
    before,after,ops=line.split("\t")
    assert before in body,before
    rows=[v for v in vectors if any(v.startswith(f"pc_vector(op: {op},") or v.startswith(f"pc_{op}(") for op in ops.split())]
    assert rows,ops
    prefix,own=body.split("record PcSoftCoeffs:",1)
    assert before in own,before
    r=test(prefix+"record PcSoftCoeffs:"+own.replace(before,after,1),rows,True)
    assert r.get("failed",0)>0,(before,str(r)[:300])
    e["mutations"].append([before,after,ops,r["failed"]])
    print("rejected",before,flush=True)
(s/"suite.lsrk").write_text(body+"\n"+make_suite(vectors))
run("python3",here/"oracle/traces.py")
Path("oracle/hashes.json").write_bytes((s/"stock.json").read_bytes())
integration=run("python3",here/"oracle/integration.py")
e["integration"]=json.loads(integration.splitlines()[-1])
print(e["integration"]["passed"])
assert e["integration"]["passed"]["core"]==e["stock_core_passed"]
assert e["integration"]["steps"]=={dim:len(v["hashes"]) for dim,v in json.loads((s/"stock.json").read_text()).items()}
assert e["laser"]==compiler_pin()
print(len(vectors),"vectors,",len(e["mutations"]),"mutants rejected")
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
for tier,result in e['integration']['saved_comparison'].items():
    print('durable_save',tier,'passed/failed/ignored',result['stock']['totals'],'on each side')
subprocess.run(["python3",here/"oracle/observed.py"],check=True)
from combined import runtime
runtime(e)
subprocess.run(["python3",here/"oracle/audit.py"],check=True)
record(e)
assert e["laser"]==compiler_pin()
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
if sys.argv[1:]==["extended"]:
    status=0
    for script in ("extended","supplement","fixtures","drawn"):
        result=subprocess.run(["python3",here/("oracle/"+script+".py")])
        status|=result.returncode
    from combined import collect
    collect()
    sys.exit(status)
