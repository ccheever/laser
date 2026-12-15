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
    for p in (r/"engine/origin-start/src").glob("*.rs"):
        shutil.copyfile(p,crate/"src"/p.name)
    shutil.copyfile(O/"harvest.rs",crate/"tests/harvest.rs")
    os.environ["OST_ROWS"] = str(S/"actual.tsv")
    run(2,["cargo","test","--locked","--offline","-p","exact-origin-start","--test","harvest"],tree)
    if mode=="harvest": shutil.copyfile(S/"actual.tsv",O/"vectors.tsv")
    assert (S/"actual.tsv").read_bytes()==(O/"vectors.tsv").read_bytes()

def lit(h):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def tests():
    code = ''
    for i,row in enumerate((O/"vectors.tsv").read_text().splitlines()):
        kind,b,k,v = row.split('\t')
        n = {'relative':0,'key':1}.get(v,len(v)//2)
        size = n if n>2 else 100
        code+=f'''pub fn test_ost_{i}() -> bool:
	var d: FixedArray[u8, {size}]=fixed_new()
	let n=ost_path(base: {lit(b)}, key: {lit(k)}, edit dst: d.as_mut_slice())
	if n!={n}: return false
'''
        if n>2: code+=f'	return d.as_slice().eq_at(0, {lit(v)})\n'
        else: code+='	return d[0]==0\n'
    return code+'''pub fn test_ost_short() -> bool:
	var d: FixedArray[u8, 80]=fixed_new()
	let n=ost_path(base: b"/", key: b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", edit dst: d.as_mut_slice())
	return n==2 and d[0]==0
'''

source='\n'.join(Path(p).read_text() for p in ['vendor/store/api/store.lsrk','path.lsrk'])
test=S/"replay.lsrk"
if mode!="k":
    mirror()
test.write_text(source+'\n'+tests())
log=run(2,[L,"test",test])
print(log[-400:])
count=int(re.search(r'(\d+)/\d+ passed',log)[1])
if mode=="k": sys.exit()
lib=S/"ost.lsrk"
lib.write_text(source)
proof=json.loads(run(1,[L,"verify",lib,"--lean","--json"]))
assert proof["lean_certify_ok"]
run(1,[L,"build",lib,"--release","--lean","--emit-abi",S,"--static-lib",S/"libost.a"])
evidence=dict(host=platform.platform(),compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
              rustc=run(1,["rustc","--version"]).strip(), commands=commands, parity=count,
              approved=proof["lean_approved_sites"],residual=proof["lean_total_sites"]-proof["lean_approved_sites"])
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+'\n')
if mode=="bench":
    import bench
    bench.measure(crate,tree,S)
