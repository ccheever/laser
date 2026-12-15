import integrate
import replay
import os, sys, subprocess, json, platform, re, shutil
from pathlib import Path
S = Path(os.environ["S"])
L = os.environ["LASER"]
O = Path("oracle")
tree = S/"tree"
crate = tree/"engine/origin-start"
mode = sys.argv[1] if len(sys.argv)>1 else "all"
commands = []
def run(rung, args, cwd=None):
    log = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    command = " ".join(map(str,args)).replace(str(S),"$S").replace(L,"$LASER")
    print(command,flush=True)
    row = dict(rung=rung, command=command, exit=log.returncode)
    commands.append(row)
    if log.returncode:
        print(log.stdout[-4000:])
        sys.exit(1)
    return log.stdout

def mirror():
    r = Path(os.environ["RUST_TREE"])
    if not tree.exists():
        shutil.copytree(r,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target","node_modules"))
    integrate.reset(tree)
    cases=integrate.probes(tree,S,run)
    (S/"cases.txt").write_text(cases)
    if mode=="harvest": (O/"cases.txt").write_text(cases)
    assert cases==(O/"cases.txt").read_text()
    shutil.copyfile(O/"harvest.rs",crate/"tests/harvest.rs")
    data=crate/"tests/data"
    data.mkdir(exist_ok=True)
    (data/"cases.rs").write_text((crate/"tests/start/refusals.rs").read_text()+
        "\npub fn inputs() -> Vec<(Why, Retry, String)> { cases() }\n")
    shutil.copyfile(O/"adapter/tags.rs",data/"tags.rs")
    shutil.copyfile(O/"reasons.rs",crate/"tests/reasons.rs")
    shutil.copyfile(O/"state.rs",crate/"tests/state.rs")
    for test,key,vectors in [("harvest","OST_ROWS","vectors.tsv"),("reasons","OST_REASONS","reasons.tsv"),("state","OST_STATE","state.tsv")]:
        os.environ[key]=str(S/vectors)
        run(2,["cargo","test","--locked","--offline","-p","exact-origin-start","--test",test,"--","--exact","harvest" if test=="harvest" else "harvest_"+test],tree)
        if mode=="harvest": shutil.copyfile(S/vectors,O/vectors)
        assert (S/vectors).read_bytes()==(O/vectors).read_bytes()

def lit(h):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def tests():
    code = ''
    for i,row in enumerate((O/"vectors.tsv").read_text().splitlines()):
        kind,b,k,v = row.split('\t')
        n = {'relative':10,'key':11}.get(v,len(v)//2)
        size = n if n>11 else 100
        code+=f'''pub fn test_ost_{i}() -> bool:
	var d: FixedArray[u8, {size}]=fixed_new()
	let n=ost_path(base: {lit(b)}, key: {lit(k)}, edit dst: d.as_mut_slice())
	if n!={n}: return false
'''
        if n>11: code+=f'	return d.as_slice().eq_at(0, {lit(v)})\n'
        else: code+='	return d[0]==0\n'
    return code+'''pub fn test_ost_short() -> bool:
	var d: FixedArray[u8, 80]=fixed_new()
	let n=ost_path(base: b"/", key: b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", edit dst: d.as_mut_slice())
	if n!=2 or d[0]!=0: return false
	var short: FixedArray[u8, 82]=fixed_new()
	let m=ost_path(base: b"/x", key: b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", edit dst: short.as_mut_slice())
	return m==2 and short[0]==0
'''

source='\n'.join(Path(p).read_text() for p in ['vendor/store/api/store.lsrk','vendor/engine/api/model.lsrk','path.lsrk','refused.lsrk','account.lsrk','launch.lsrk','run.lsrk'])
test=S/"replay.lsrk"
if mode not in ("k","mutant","adapter"):
    mirror()
test.write_text(source+'\n'+tests()+replay.reasons()+replay.state()+replay.cases())
def wasm():
    n=test.read_text().count("pub fn test_ost_")
    info=run(2,[L,"build",test,"--release","--target=wasm32","--lean","-o",S/"replay.wasm"])
    print(info[-250:])
    print(run(2,["node",O/"wasm.js",S/"replay.wasm",str(n)]))
    return n
if mode=="mutant":
    wasm()
    sys.exit()
log=run(2,[L,"test",test])
print(log[-400:])
count=int(re.search(r'(\d+)/\d+ passed',log)[1])
if mode=="k": sys.exit()
assert wasm()==count
lib=S/"ost.lsrk"
lib.write_text(source)
proof=json.loads(run(1,[L,"verify",lib,"--lean","--json"]))
assert proof["lean_certify_ok"]
run(1,[L,"build",lib,"--release","--lean","--emit-abi",S,"--static-lib",S/"libost.a"])
if mode in ("all","adapter"):
    integrate.install(tree,S)
    for name in ["harvest.rs","reasons.rs","state.rs"]: (crate/"tests"/name).unlink(missing_ok=True)
    for package in ["exact-origin-start","exact-auth-door"]:
        result=run(3,["cargo","test","--locked","--offline","-p",package],tree)
        (S/(package+".log")).write_text(result)
        passed=sum(map(int,re.findall(r"test result: ok\. (\d+) passed",result)))
        assert passed>0
        commands[-1]["passed"]=passed
        print(package,passed)
evidence=dict(host=platform.platform(),compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
              rustc=run(1,["rustc","--version"]).strip(), commands=commands, parity=count,
              approved=proof["lean_approved_sites"],residual=proof["lean_total_sites"]-proof["lean_approved_sites"])
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+'\n')
if mode=="bench":
    import bench
    bench.measure(crate,tree,S)
