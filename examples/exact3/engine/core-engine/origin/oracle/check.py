import csv, hashlib, json, os, platform, re, subprocess, sys, shlex
from pathlib import Path as P

laser=os.environ["LASER"]
work=P(os.environ["TMPDIR"])
abi=work/"abi"
src=work/"origin.lsrk"
probe=work/"test.lsrk"
report=dict(host=platform.platform(),exact3=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],
            laser_sha256=hashlib.sha256(P(laser).read_bytes()).hexdigest(),rungs={},passed=False)
stage={}
def clean(s):
    for a,b in [(laser,"laser"),(str(work),"$TMPDIR"),(os.environ.get("RUST_TREE","$RUST_TREE"),"$RUST_TREE")]:
        s=s.replace(a,b)
    return s

def run(*cmd,cwd=None,negative=False,stdout_only=False):
    name=clean(shlex.join(map(str,cmd)))
    stage.setdefault("commands",[]).append(name)
    print(name,flush=True)
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE if stdout_only else subprocess.STDOUT,text=True)
    if negative:
        if p.returncode and re.search(r"AssertionError.*laser_test_ce_",p.stdout): return p.stdout
    elif p.returncode==0: return p.stdout
    raise RuntimeError(f"{name} returned {p.returncode}\n{clean((p.stdout+(p.stderr or ""))[-3000:])}")

from vectors import join, tests, focus
import sweep

def build():
    global stage
    stage=report["rungs"][1]={}
    abi.mkdir(exist_ok=True)
    latest=max(p for p in P("../../../base/snapshot").iterdir() if p.name.isdigit())
    for vendor in P("vendor/base").glob("*/*.lsrk"):
        assert vendor.read_bytes()==(latest/vendor.name).read_bytes()
        print(vendor,"matches",latest.name)
        stage.setdefault("vendor",{})[str(vendor)]=latest.name
    # Project only the host predicate and its exact prerequisites. The
    # aggregate includes data/support/haptic.lsrk from this same module.
    plan=P("vendor/plan/sources.lsrk").read_text()
    expected=plan[plan.index("const PLAN_RUNNER_OWNED_SOURCES:"):plan.index("fn plan_raw_for_icon")]
    expected+=plan[plan.index("fn plan_semantics_words("):plan.index("@export_abi\npub fn plan_account_field")].rstrip()+"\n"
    assert P("support/sources.lsrk").read_text()==expected
    src.write_text(join())
    report["source_sha256"]=hashlib.sha256(src.read_bytes()).hexdigest()
    for arch in ["native64","wasm32"]:
        flags=["--lean","--target="+arch]
        result=json.loads(run(laser,"verify",src,*flags,"--json"))
        assert result["ok"] and result["lean_certify_ok"] and result["verification_mode"]=="lean4"
        n=result["lean_approved_sites"]
        stage[arch]=dict(approved=n,residual=result["lean_total_sites"]-n)
        args=["-o",work/"origin.wasm"] if arch=="wasm32" else ["--emit-abi",abi,"--static-lib",abi/"liborigin.a"]
        run(laser,"build",src,*flags,"--release",*args)
    assert ("git "+report["compiler"][:12]) in (abi/"origin.rs").read_text().splitlines()[0]
    stage["passed"]=True

def replay():
    stage['vectors']=len(P('oracle/capture.tsv').read_text().splitlines())
    source=join()+tests()
    probe.write_text(source)
    if "sweep" in sys.argv:
        wasm=work/"fault.wasm"
        run(laser,"build",probe,"--lean","--target=wasm32","--release","-o",wasm)
        assert int(run("node",P(os.environ["CE_ROOT"])/"oracle/wasm_test.js",wasm))>0
        return
    result=json.loads(run(laser,"test",probe,"--json"))
    assert result["ok"] and not result["failed"] and len(result["entries"])==1
    entry=result["entries"][0]
    assert entry["status"]=="complete" and P(entry["path"])==probe
    n=result["passed"]
    assert n and n==len(entry["tests"]) and all(t["status"]=="passed" for t in entry["tests"])
    print(n,"tests passed on three arms",flush=True)
    stage.update(tests=n,arms=["native -O3","ASan/UBSan forced checks","Pilot"])
    if "quick" in sys.argv: return
    wasm=work/"test.wasm"
    run(laser,"build",probe,"--lean","--target=wasm32","--release","-o",wasm)
    run("node","oracle/empty_reader.js",wasm)
    stage["wasm"]=int(run("node","../oracle/wasm_test.js",wasm))
    assert n==stage["wasm"]
    stage["sweeps"]=sweep.verify()
    stage["test_source_sha256"]=sweep.digest(source.encode())
    stage["oracle_sha256"]={str(p):sweep.digest(p.read_bytes()) for p in sorted(P("oracle").rglob("*"))
                            if p.is_file() and p.suffix in (".rs",".py",".js",".lsrk",".txt",".tsv")}
    stage["mutations"]=[]
    programs={}
    for a,b in [("changed=current!=dark","changed=current==dark"),("cutoff>=0.0","cutoff>0.0"),("at==due","at!=due"),
                 ("if facts: return 9","if facts: return 10"),("if admitted: return 2","if admitted: return 4"),
                 ("and not covered","and covered"),("if not success: return 6","if not success: return 10"),
                 ("if prior==6: return 7","if prior==6: return 8"),("if changed: return 4","if changed: return 2"),
                 ("if painted: return paint","if painted: return style"),("if prior==3: return 4\n\tif prior==4: return 5","if prior==3: return 5\n\tif prior==4: return 5"),
                 ("if url==2: return 2","if url==1 or url==2: return 2"),
                 ("if target and handler: return 1\n\tif fallback: return 5","if fallback: return 5\n\tif target and handler: return 1"),
                 ("if modal: return 3","if modal: return 4"),("dialog and cancel","dialog or cancel"),
                 ("if tag==11: return 10","if tag==11: return 0"),("order[count]=order[j]","order[count]=0"),
                 ("parent.key==r.parent","parent.key!=r.parent"),("parent.observed==0","parent.observed!=0"),
                 ("fences[i]==at","fences[i]!=at"),("return not resolved or","return resolved or"),
                 ("not plan_host_owned_source(name)","plan_host_owned_source(name)"),
                 ("if visited.at(pos)!=0","if visited.at(pos)==0"),
                 ("if e.tag==2: generation=live","if e.tag==1: generation=live"),
                 ("entry.meta=meta","entry.meta=source[0].meta"),("return fields[base+8]","return fields[base]"),
                 ("if row.number==number:","if row.number!=number:"),("stage.target=1","stage.target=0"),("stage.published=1","stage.published=0"),
                 ("dst[end+i]=suffix[i]","dst[end+i]=0"),("ce_origin_literal(name:b\"hideWindow\"","ce_origin_literal(name:b\"hideWinDow\""),
                 ("handles[i]=rows.at(i)-drop","handles[i]=rows.at(i)"),
                 ("let handle=store.count+1","let handle=store.count+2"),
                 ("queues+=2","queues+=1"),("engine.view!=0 and available","engine.view==0 and available"),
                 ("if prior==5: success=projected","if prior==5: success=ok"),
                 ("if closed: release=1","if closed: release=0"),
                 ("if data: enabled=1","if data: enabled=0"),
                 ("visits=0","visits=1"),("candidate.eq_at(0,sought)","not candidate.eq_at(0,sought)")]:
        assert source.count(a)==1,a
        name,=[f for f in sweep.files() if a in P(f).read_text()]
        if name not in programs:
            programs[name]=focus(name)
            # The exact unmodified focused program must also pass.
            check_probe(work/"baseline.lsrk",programs[name],False)
        assert programs[name].count(a)==1,a
        result=check_probe(work/"mutant.lsrk",programs[name].replace(a,b),True)
        failure=re.search(r"laser_(test_ce_\w+)",result)[1]
        stage["mutations"].append([a,b,failure])

def check_probe(path,program,negative):
    path.write_text(program)
    dest=path.with_suffix(".wasm")
    run(laser,"build",path,"--lean","--target=wasm32","--release","-o",dest)
    return run("node","../oracle/wasm_test.js",dest,negative=negative)

def main():
    global stage
    if "quick" in sys.argv or "sweep" in sys.argv: return replay()
    build()
    stage=report["rungs"][2]={}
    if "k" not in sys.argv:
        import workspace
        if "bench" in sys.argv: return workspace.bench(run)
        report["rustc"]=run("rustc","--version").strip()
        assert report["rustc"].startswith("rustc 1.100.1 ")
        for row in csv.DictReader(open("coverage.csv")):
            assert (workspace.rust/row["rust_path"]).read_bytes().count(b"\n")==int(row["rust_lines"])
        workspace.strings(run,stage)
        workspace.numbers(run,stage)
        vec,stage["stock_native_observation"]=workspace.harvest(run)
        path=P("oracle/capture.tsv")
        if "record" in sys.argv:
            path.write_text(vec)
            P("oracle/boundary.txt").write_bytes(workspace.boundary.read_bytes())
        assert workspace.boundary.read_bytes()==P("oracle/boundary.txt").read_bytes()
        assert vec and path.read_text()==vec,"Rust answers differ"
    replay()
    if "slice" in sys.argv:
        report["passed"]=True
        return
    if "k" not in sys.argv:
        stage["passed"]=True
        report["verified_rung"]=2
        stage=report["rungs"][3]={"passed":False}
        import integration
        integration.contract(run,stage,"stock_contract")
        workspace.integrated(run,stage,abi)
        integration.suites(run,stage)
        if not stage["passed"]:
            assert stage["stock_contract"]==stage["adapted_contract"]
            print("Rung 2 passed. Stock and adapted contract builds both failed with E0063.")
            return
    report["passed"]=True

if __name__=="__main__":
    try: main()
    except Exception as exc:
        report["error"]=clean(str(exc))
        raise
    finally:
        if not {"quick","k","bench","sweep"}.intersection(sys.argv):
            P("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
