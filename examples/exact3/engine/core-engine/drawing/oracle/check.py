"""Drawing differential, with all generated sources in the Cargo scratch area."""
from collections import Counter
import hashlib
import bridge
import owners
import motion
import values
import csv
import records
import flight
import deps
import integrated
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

root = Path.cwd()
work = Path(os.environ["TMPDIR"])
rust = Path(os.environ["RUST_TREE"])
laser = os.environ["LASER"]
abi = work / "abi"
source = work / "drawing.lsrk"
report = dict(exact3=os.environ["EXACT3_PIN"], compiler=os.environ["K_PIN"],
              host=platform.platform(), rustflags=os.environ.get("RUSTFLAGS"), rungs={})
mode = sys.argv[1] if len(sys.argv)>1 else "check"
features = ["--features","canvas-draw,development"]


def run(cmd, cwd=root, fail=False):
    parity=cmd[:2]==[laser,"test"] and not fail
    if parity:
        cmd=[*cmd,"--json","--native-timeout-ms","3600000"]
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if (p.returncode != 0) != fail:
        print(p.stdout[-3000:], file=sys.stderr)
        raise RuntimeError(f"{cmd[:3]} returned {p.returncode}")
    if parity:
        data=json.loads(p.stdout)
        assert data["ok"] and not data["entry_errors"]
        assert [x["path"] for x in data["entries"]]==[str(path) for path in cmd[2:-3]]
        assert all(x["status"]=="complete" and x["tests"] for x in data["entries"])
        assert data["passed"]==sum(len(x["tests"]) for x in data["entries"])
        return data["passed"]
    return p.stdout


def stock_args(overlay=None):
    cmd = ["cargo","test","--target-dir",str(work/"stock"),"--config",'profile.dev.package."*".opt-level=0',"--no-run","--offline","--locked","-p","exact-core-engine",
           *features,"--lib","--test","motion_press_keyframes","--message-format=json"]
    if overlay:
        cmd=cmd[:2]+cmd[6:]
    messages = run(cmd,overlay or rust)
    libs = {}
    paths = set()
    for line in messages.splitlines():
        if not line.startswith("{"):
            continue
        row = json.loads(line)
        if row["reason"] == "compiler-artifact":
            for file in row["filenames"]:
                paths.add(Path(file).parent)
                if file.endswith(".rlib"):
                    libs[row["target"]["name"]] = Path(file)
    args = ["rustc","--edition=2021","--cfg","test","--cfg",'feature="canvas-draw"',*os.environ["RUSTFLAGS"].split(),"-Awarnings"]
    for path in sorted(paths):
        args += ["-L",str(path)]
    for name in ["exact_plan","exact_core_engine","exact_engine_api","exact_scene",
                 "contract","exact_core_plan","exact_canvas","exact_core_link"]:
        args += ["--extern", f"{name}={libs[name]}"]
    return cmd,args


def public_cases(overlay=None):
    cmd,args=stock_args(overlay)
    driver=work/"public.rs"
    driver.write_text(Path("oracle/capture.rs").read_text().split("fn constructors(")[0]+
                      Path("oracle/publication.rs").read_text()+Path("oracle/posted.rs").read_text())
    exe=work/("public_adapted" if overlay else "public_stock")
    run([*args,driver,"-L",abi,"-o",exe])
    if not overlay:
        return run([exe])
    expected=public_cases()
    def probe(**flags):
        return subprocess.run([exe],env=dict(os.environ,**flags),text=True,capture_output=True,timeout=30)
    good=probe(CE_REQUIRE_TRACE="1")
    (work/"public.stdout").write_text(good.stdout)
    (work/"public.expected").write_text(expected)
    assert good.returncode==0 and good.stdout==expected,good.stderr[-800:]
    entries=["store_stamps","load_stamps","roster_load","roster_count","roster_row","ce_drawing_data","remember","restore","count","acknowledgement","ce_drawing_posted","ce_drawing_event","ce_drawing_commit",
             "ce_core_drawing_acknowledge_canvas","ce_core_drawing_drawing_only","ce_core_drawing_new",
             "ce_core_drawing_refuse_canvas","ce_core_drawing_take_canvas_revision","ce_core_drawing_deliver",
             "ce_drawing_ack","ce_drawing_clock","ce_drawing_coordinate","ce_drawing_publish_clock",
             "ce_drawing_source","ce_drawing_ticket","ce_drawing_name","ce_drawing_names"]
    for entry in entries:
        assert "DRAW_CALL "+entry+"\n" in good.stderr,entry
        skipped=probe(CE_DRAW_SKIP=entry)
        assert skipped.returncode!=0 or skipped.stdout!=expected,entry
    return dict(passed=len(expected.splitlines()),rejected=entries,command="rustc public.rs against stock and adapted libraries")


def capture():
    cmd,args=stock_args()
    exe = work / "capture"
    driver=work/"capture.rs"
    parts=[f'#[path="{rust}/engine/core-engine/src/draw_resources.rs"] mod draw_resources;']
    parts.append(f'#[path="{rust}/engine/core-engine/src/draw_records.rs"] mod draw_records;')
    parts.extend(Path("oracle/"+name+".rs").read_text() for name in ("capture","resources","records","publication","motion"))
    driver.write_text("\n".join(parts))
    run([*args,driver,"-o",exe])
    result = run([exe])
    os.environ["CE_DRAW_TRANSPORT"]=str(root/"vendor/plan/values/transport.rs")
    run([*args,"oracle/values.rs","-o",work/"values"])
    values_text=run([work/"values"])
    if mode=="capture":
        Path("oracle/values.txt").write_text(values_text)
    assert values_text==Path("oracle/values.txt").read_text()
    probes="".join(line+"\n" for line in result.splitlines() if line.startswith("probe "))
    result="".join(line+"\n" for line in result.splitlines() if not line.startswith("probe "))
    if mode=="capture":
        Path("oracle/probes.txt").write_text(probes)
    assert probes==Path("oracle/probes.txt").read_text()
    lines=result.splitlines()
    motion="\n".join(r for r in lines if r.startswith("motion "))+"\n"
    result="\n".join(r for r in lines if not r.startswith("motion "))+"\n"
    if mode == "capture":
        Path("oracle/motion.txt").write_text(motion)
        Path("oracle/vectors.txt").write_text(result)
    assert motion==Path("oracle/motion.txt").read_text()
    if result != Path("oracle/vectors.txt").read_text():
        (work/"observed.txt").write_text(result)
        raise ValueError("stock oracle differs from committed vectors")
    report["rungs"][2].update(harvest=" ".join(cmd).replace(str(work),"$TMPDIR"), vectors=len(result.splitlines()))


def build():
    report["rustc"] = run(["rustc","--version"],rust).strip()
    assert report["rustc"].startswith("rustc 1.100.1 ")
    report["sha256"] = hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    report["source"] = hashlib.sha256(source.read_bytes()).hexdigest()
    for arch in ("native64","wasm32"):
        flags = ["--lean","--target="+arch]
        data = json.loads(run([laser,"verify",source,*flags,"--json"]))
        assert data["lean_certify_ok"] and data["ok"]
        approved = data["lean_approved_sites"]
        more = ["--emit-abi",abi,"--static-lib",abi/"libdrawing.a"] if arch=="native64" else ["-o",work/"drawing.wasm"]
        run([laser,"build",source,*flags,"--release",*more])
        report["rungs"].setdefault(1,{})[arch] = dict(
            commands=["laser verify drawing.lsrk --json "+" ".join(flags),
                      "laser build drawing.lsrk --release "+" ".join(flags+list(map(lambda x:str(x).replace(str(work)+"/",""),more)))],
            approved=approved, residual=data["lean_total_sites"]-approved)
    assert report["compiler"][:12] in (abi/"drawing.rs").read_text().splitlines()[0]


def replay():
    lines = []
    for i, line in enumerate(Path("oracle/vectors.txt").read_text().splitlines()):
        op,*fields = line.split()
        if op not in ("select","new"): continue
        lines.append(f"pub fn test_ce_drawing_{op}_{i}() -> bool:")
        if op == "select":
            n,answer,*ids = fields
            lines += ["\tvar s: FixedArray[u32, 1]=fixed_new()",
                      "\tvar d: FixedArray[u32, 8]=fixed_new()"]
            for j, v in enumerate(ids):
                lines.append(f"\td[{j}]={v}")
            lines.append(f"\treturn ce_requires_draws(surfaces: s.as_slice().take({n}), drawers: d.as_slice().take({len(ids)}))=={answer}")
        else:
            assert op=="new"
            inc,boot,hit,bits,answer = fields
            lines.append(f"\treturn ce_core_drawing_new(session: 1, incarnation: {inc}, open: {boot}, selected: {hit}, scale: {bits})=={answer}")
    return "\n".join(lines)+"\n"


def resources():
    lines=[Path("oracle/resource_tests.lsrk").read_text()]
    for row in Path("oracle/vectors.txt").read_text().splitlines():
        if not row.startswith("resource "): continue
        _,op,t,stamp,block,mask=row.split()
        args=f"edit book: book.as_mut_slice(), edit tickets: tickets.as_mut_slice(), ticket: {t}"
        expr=f"ce_draw_settle({args})" if op=="0" else f"ce_draw_issue(edges: edges.as_slice(), {args}, name: {op})"
        lines.append(f"\tif {expr}!=0: return false")
        lines.append("\tif ce_drawing_status(edges: edges.as_slice(), book: book.as_slice(), drawer: 1, edit result: result.as_mut_slice())!=0: return false")
        lines.append(f"\tif result[0]!={stamp} or result[1]!={block} or result[2]!=2: return false")
        lines.append(f"\tif ce_drawing_wakes(edit book: book.as_mut_slice(), edit names: names.as_mut_slice())!={int(mask!= '0')}: return false")
        if mask!="0": lines.append(f"\tif names[0]!={mask}: return false")
    return "\n".join(lines)+"\n\treturn true\n"


def probes():
    body="""pub fn test_ce_drawing_probes() -> bool:
	var edges: FixedArray[u32,3]=fixed_new()
	var book: FixedArray[u64,4]=fixed_new()
	var result: FixedArray[u64,3]=fixed_new()
	edges[0]=1
	edges[1]=1
	edges[2]=1
	book[1]=1
	book[2]=1
	var prior: u64=0
"""
    for row in Path("oracle/probes.txt").read_text().splitlines():
        _,again,bypass,stamp,block,reads=row.split()
        body+=f"""	if ce_drawing_probe(edges:edges.as_slice(), book:book.as_slice(), drawer:1,again:{again},bypass:{bypass},prior:,edit result:result.as_mut_slice())!=0: return false
	if result[0]!={stamp} or result[1]!={block} or result[2]!={reads}: return false
	prior=result[2]
"""
    return body+"\treturn prior==6\n"


def test():
    rows=Path("oracle/vectors.txt").read_text().splitlines()
    extra=[r for r in rows if r.split()[0] not in ("new","select","resource","clock","flight","whole")]
    body = source.read_text()+"\n"+probes()+replay()+resources()+records.records(extra)+flight.flight(rows)
    for path in sorted(Path("oracle").glob("draw*_tests.lsrk"))+[Path("oracle/inputs_tests.lsrk")]:
        body+="\n"+path.read_text()
    body+="\n"+Path("oracle/events_tests.lsrk").read_text()
    driver = work/"replay.lsrk"
    driver.write_text(body)
    output = run([laser,"test",driver])
    print("Three-arm replay passed",output,flush=True)
    report["rungs"][2].update(command="laser test replay.lsrk", passed=output)
    wasm = work/"wasmtests.lsrk"
    wasm.write_text(body.replace("pub fn test_ce_drawing_", "@export_abi\npub fn test_ce_drawing_"))
    run([laser,"build",wasm,"--lean","--release","--target=wasm32","-o",work/"tests.wasm"])
    count=int(run(["node","oracle/wasm.js",work/"tests.wasm"]))
    assert count==report["rungs"][2]["passed"]
    report["rungs"][2].update(wasm=count)
    if mode=="test":
        return
    faults = [("surfaces[i]==drawers[j]", "surfaces[i]!=drawers[j]"),("scale==0","scale==1")]
    faults += [("if not keep:", "if keep:"),("book[at]+=1","book[at]+=0"),("book[at]-=1","book[at]-=0"),("stamp<book","stamp>book"),("book[names[i]*3]=0","book[names[i]*3]=1")]
    faults += [("q[p+CE_DRAW_MOUNT]=q[p+CE_DRAW_FIRST]","q[p+CE_DRAW_MOUNT]=0"),
               ("if reply==1:","if reply==0:"),("if reply>=3:","if reply>=2:"),
               ("q[p+CE_DRAW_VERSION]!=version","q[p+CE_DRAW_VERSION]==version"),
               ("q[p+CE_DRAW_RESET]=1","q[p+CE_DRAW_RESET]=0"),
               ("q[p+CE_DRAW_RECORDER]=q[0]","q[p+CE_DRAW_RECORDER]=0"),
               ("if block!=0:","if block==0:")]
    faults += [("if c[9]==0: c[10]=1","if c[9]==0: c[10]=0"),
               ("if c[7]==outer: return c[8]","if c[7]==outer: return c[7]"),
               ("if verdict==2: return 0","if verdict==2: return 1"),
               ("if not current: return 6","if not current: return 5")]
    faults += [("if paired and dark:", "if paired or dark:"),("if size<word.len:","if size<=word.len:"),
               ("name.len==10","name.len==9"),("0x42800000","0x42000000")]
    faults += [("if bypass: result[1]=0","if not bypass: result[1]=0"),
               ("reads+=scratch[2]","reads+=0"),("return words*2+2","return words*2+1")]
    faults += [("if tag==1: return 1","if tag==1: return 0")]
    for old,new in faults:
        assert old in body, old
        driver.write_text(body.replace(old,new))
        out = run([laser,"test",driver],fail=True)
        assert "FAIL test_ce_" in out and "3-arm parity" in out, out[-500:]
    report["rungs"][2]["refused"] = faults
    driver.write_text(body)


def bench():
    import resource
    exe = work/"bench"
    (work/"bench.rs").write_text((abi/"drawing.rs").read_text()+"\n"+Path("oracle/bench.rs").read_text())
    run(["rustc","--edition=2021","-O",work/"bench.rs","-L",abi,"-lstatic=drawing","-o",exe])
    print("interned drawer selection, 20000 calls, 32 surfaces, 16 drawers")
    print("pair,rust_ns,k_ns")
    proc = subprocess.Popen([exe], stdout=subprocess.PIPE, text=True)
    pid, status, usage = os.wait4(proc.pid,0)
    proc.returncode = os.waitstatus_to_exitcode(status)
    assert proc.returncode==0
    print(proc.stdout.read().strip())
    print("combined peak ru_maxrss",usage.ru_maxrss,"input bytes",48*4)


def sweeps():
    def read(path):
        with path.open() as f:
            return list(csv.DictReader(f,delimiter="\t"))
    def key(row):
        return tuple(row[c] for c in ("file","line","was","became"))
    known=Counter(key(row) for row in read(Path("mutation-survivors.tsv")))
    seen=Counter()
    totals={}
    for file in Path("join.list").read_text().splitlines()+["oracle/adapter/values.lsrk"]+["retained/"+n+".lsrk" for n in owners.owners]:
        lines=Path(file).read_text().splitlines()
        rows=read(Path("oracle/sweeps")/Path(file).with_suffix(".tsv").name)
        assert len(rows)==40 or (file in ("oracle/adapter/values.lsrk","actions.lsrk") and rows)
        for row in rows:
            assert row["file"]==file and row["source"]==lines[int(row["line"])-1].strip(),row
            if row["result"]=="SURVIVED":
                seen[key(row)]+=1
            else:
                assert row["result"]=="refused",row
        pin=Path("oracle/sweeps")/Path(file).with_suffix(".pin").name
        if not pin.exists(): pin=Path("oracle/sweeps/compiler.txt")
        totals[file]=dict(compiler=pin.read_text().strip(),sample=len(rows),refused=sum(row["result"]=="refused" for row in rows))
    assert known==seen,(known-seen,seen-known)
    return dict(command="./oracle/mutate.sh draw_resources draw_controls draw_records drawing inputs oracle/adapter/values actions events "+" ".join("retained/"+n for n in owners.owners),seed=1,results=totals)


def boundary():
    differential=report["rungs"].get(2,report["rungs"].get("2"))
    differential["bridge"]=bridge.replay(work,abi,stock_args()[1],run)
    program=deps.select()
    assert program==(work/"deps.lsrk").read_text()
    driver=work/"dependency_tests.lsrk"
    body=program+"\n"+motion.cases()+"\n"+values.cases()
    driver.write_text(body.replace("pub fn test_ce_drawing_", "@export_abi\npub fn test_ce_drawing_"))
    wasm=work/"dependency_tests.wasm"
    run([laser,"build",driver,"--lean","--release","--target=wasm32","-o",wasm])
    count=int(run(["node","oracle/wasm.js",wasm]))
    assert count==differential["motion"]["passed"]+differential["values"]["passed"]
    differential["dependency_wasm"]=dict(command="node oracle/wasm.js dependency_tests.wasm",passed=count)
    print("bridge",differential["bridge"]["rows"],"dependency wasm",count,flush=True)


def integrate():
    report["rungs"].pop("3",None)
    report["owners"]=owners.build(work,abi,run,laser)
    report["dependencies"]=integrated.dependencies(work,abi,run,laser,deps.select())
    boundary()
    report["rungs"][3]=integrated.check(rust,work,abi,features)
    if report["rungs"][3]["motion"]["exit"]==0:
        report["rungs"][3]["public"]=public_cases(work/"integrated")
    report["rungs"].get(2,report["rungs"].get("2"))["saved_sweeps"]=sweeps()
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    if not report["rungs"][3]["passed"] or not report["rungs"][3]["bypass_refused"]:
        raise SystemExit(1)


def main():
    source.write_text("\n".join(Path(p).read_text() for p in Path("join.list").read_text().splitlines() if p!="actions.lsrk"))
    if mode=="public-probe":
        os.environ["CE_PROBE_BINDINGS"]="1"
        tree=integrated.install(rust,work,abi)
        result=public_cases(tree)
        print(result)
        path=Path("evidence.json")
        if path.exists():
            snapshot=json.loads(path.read_text())
            assert snapshot["source"]==hashlib.sha256(source.read_bytes()).hexdigest()
            assert snapshot["compiler"]==report["compiler"]
            assert snapshot["exact3"]==report["exact3"]
            if "3" in snapshot["rungs"]:
                snapshot["rungs"]["3"]["public"]=result
                path.write_text(json.dumps(snapshot,indent=2)+"\n")
        return
    if mode=="public":
        return print(public_cases())
    if mode=="owners":
        return owners.build(work,abi,run,laser)
    if mode=="bridge":
        return print(bridge.replay(work,abi,stock_args()[1],run))
    if mode in ("integrate","boundary"):
        snapshot=json.loads(Path("evidence.json").read_text())
        assert snapshot["source"]==hashlib.sha256(source.read_bytes()).hexdigest()
        assert snapshot["compiler"]==report["compiler"]
        report.update(snapshot)
        if mode=="boundary":
            boundary()
            return Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
        return integrate()
    report["rungs"][2] = {}
    if mode!="test":
        build()
        if mode=="bench": return bench()
        capture()
    test()
    if mode!="test":
        report["rungs"][2]["motion"]=motion.replay(work,deps.select("motion"),run,laser)
        assert report["rungs"][2]["motion"]["passed"]==7
        report["rungs"][2]["values"]=values.replay(work,deps.select("values"),run,laser)
        assert report["rungs"][2]["values"]["passed"]==10
        report["rungs"][2]["probes"]=len(Path("oracle/probes.txt").read_text().splitlines())
        if mode!="check": report["rungs"][2]["saved_sweeps"]=sweeps()
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
        if mode=="check": integrate()


if __name__=="__main__":
    main()
