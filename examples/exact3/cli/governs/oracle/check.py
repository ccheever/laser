from record_inputs import fixtures
from replay import replay
from mutate import mutations
from integrate import integrated
import os, platform, sys, json, subprocess, pathlib, re
from pathlib import Path
root = Path(os.environ["LANE_ROOT"])
s = root/"scratch"
rust = root/"rust"
laser = os.environ["LASER"]
e = dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
         compiler=re.search(r"Current pin: ([a-f0-9]{40})",(Path(os.environ["KPORT"])/"COMPILER.md").read_text())[1],
         host=platform.platform(), commands=[])
def run(*args, cwd=None, reject=False):
    cmd=list(map(str,args))
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    e["commands"].append(dict(cmd=" ".join(cmd).replace(str(root),"$LANE_ROOT"),exit=p.returncode))
    if bool(p.returncode)!=reject:
        print(p.stdout[-2000:],p.stderr[-2000:])
        raise RuntimeError(cmd)
    return p.stdout

def lit(x):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in x)+'"'

def harvest(bench):
    (s/"record_inputs.rs").write_text(fixtures(rust))
    discovery=(rust/"cli/governs/src/discover.rs").read_text().split("let dir = scratch(")[1].split(");\n        let targets")[0]
    (s/"discovery_inputs.rs").write_text(discovery)
    raw=run("cargo","build","--release","--offline","--locked","--message-format=json","-p","exact-governs",cwd=rust)
    libs={}
    for row in map(json.loads,raw.splitlines()):
        if row['reason']=='compiler-artifact' and row['filenames'][0].endswith(('.rlib','.so')):
            libs[row['target']['name']]=row['filenames'][0]
    flags=["--edition=2021","-O","-Cpanic=abort","-Clto=thin","-L",s/"target/release/deps"]
    for path in sorted(set(Path(x).parent for x in libs.values())): flags.extend(["-L",path])
    for name in ['serde_json','exact_governs','exact_op']:
        flags.extend(['--extern',name+'='+libs[name]])
    if bench: flags.extend(["--cfg","bench","-L",s,"-lstatic=gv"])
    run("rustc",Path("oracle/harvest.rs").resolve(),*flags,"-o",s/"oracle",cwd=rust)
    if bench: return
    data=run(s/"oracle")
    Path("oracle/vectors.jsonl").write_text(data)
    return list(map(json.loads,data.splitlines()))

def tests(rows):
    test="""
fn gv_compare(s, expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u32,256]=fixed_new()
	let n=gv_scan(s:, edit dst: dst.as_mut_slice())
	if n!=expected.len: return false
	for i in 0..<n:
		if dst[i]!=as_u32(expected[i]): return false
	return true

pub fn test_gv_cite() -> bool:
	facets no_gc, fuel
"""
    for op,x,y in rows:
        if op!="scan":continue
        test+=f'\tif not gv_compare(s: {lit(x.encode())}, expected: {lit(y)}): return false\n'
    return test+'\treturn true\n'

def main():
    source='\n'.join(Path(x).read_text() for x in ["vendor/diag/text.lsrk","cite.lsrk"])
    k=s/"gv.lsrk"
    k.write_text(source)
    v=json.loads(run(laser,"verify",k,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"]
    e["rung1"]=dict(approved=v["lean_approved_sites"],residual=v["lean_total_sites"]-v["lean_approved_sites"])
    run(laser,"build",k,"--release","--lean","--emit-abi",s/"abi","--static-lib",s/"libgv.a")
    if sys.argv[1:]==["bench"]:
        harvest(True)
        samples=[]
        for i in range(6):
            pair={}
            for arm in (["Rust","K"] if i%2==0 else ["K","Rust"]):
                ns=run("/usr/bin/time","-o",s/"rss","-f","%M",s/"oracle",arm)
                pair[arm]=[int(ns),int((s/"rss").read_text())]
            print(pair)
            samples.append(pair)
        Path("oracle/bench.json").write_text(json.dumps({"scan_1000_ns_rss_kib":samples},indent=2)+"\n")
        return
    rows=harvest(False)
    test=s/"replay.lsrk"
    test.write_text(source+tests(rows))
    answer=run(laser,"test",test,"--json")
    print(answer[:500])
    e["rung2"]=dict(vectors=len(rows),result=json.loads(answer),mutations=[])
    for old,new in [("j-i!=4","j-i!=3"),("k-i>2","k-i>1"),("i+5","i+4"),("s[at-1]==95","s[at-1]==96"),('v: b" or "','v: b" xx "'),("dst[n]=start","dst[n]=end")]:
        assert old in source
        test.write_text(source.replace(old,new,1)+tests(rows))
        result=run(laser,"test",test,"--json",reject=True)
        assert json.loads(result)["failed"]==1, result
        e["rung2"]["mutations"].append([old,new])
    joined="\n".join(Path(x).read_text() for x in ["vendor/diag/"+n+".lsrk" for n in ("text","pool","parse","json","record")]+["cite.lsrk","pool.lsrk","record.lsrk","tree.lsrk","copied.lsrk","answer.lsrk","discover.lsrk","checks.lsrk","cli.lsrk","lib.lsrk"])
    k=s/"all.lsrk"
    k.write_text(joined)
    run(laser,"build",k,"--release","--lean","--emit-abi",s/"abi","--static-lib",s/"liball.a")
    build=json.loads(run(laser,"build",k,"--release","--lean","--target=wasm32","-o",s/"all.wasm","--json"))
    e["wasm"]=json.loads(run("node","oracle/wasm.mjs"))
    e["wasm"]["bytes"]=build["wasm_bytes"]
    print(e["wasm"],flush=True)
    test.write_text(joined+replay(rows))
    v=json.loads(run(laser,"verify",k,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"]
    e["rung1"]["joined"]=dict(approved=v["lean_approved_sites"],residual=v["lean_total_sites"]-v["lean_approved_sites"])
    e["rung2"]["joined"]=json.loads(run(laser,"test",test,"--json"))
    passed=integrated(s,rust,e)
    edits=mutations(s,joined,laser)
    e["rung2"]["mutations"].extend(edits)
    e["commands"].append(dict(cmd="$LASER build mutant{i}.lsrk --release --lean --target=wasm32 -o mutant{i}.wasm --json && node oracle/wasm.mjs mutant{i}.wasm",count=len(edits),expected=[0,1],refused=sum(m[-1]!=None for m in edits)))
    Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
    if any(m[-1] is None for m in edits): sys.exit("mutation survived")
    if not passed: sys.exit("integration failed, see oracle/failures")
if __name__=="__main__": main()
