"""Build a pinned Rust oracle and compare K's complete result and borrowed state."""
import csv,hashlib,json,os,platform,re,runpy,shutil,struct,subprocess,sys
from pathlib import Path

S=Path(os.environ["S"])
root=Path.cwd()
group=root.name
rust=Path(os.environ["RUST_TREE"]).resolve()
laser=os.environ["LASER"]
commands=[]
mode=sys.argv[1] if len(sys.argv)>1 else "check"
assert mode in ("check","record","test")

def run(args,name,allowed=(0,),env=None):
    print(group,name,flush=True)
    p=subprocess.run(args,text=True,capture_output=True,env={**os.environ,**(env or {})})
    (S/(name+".log")).write_text(p.stdout+"\n"+p.stderr)
    cmd=" ".join(map(str,args)).replace(str(S),"$S").replace(laser,"$LASER")
    cmd=cmd.replace(str(rust),"$RUST_TREE").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    if env: cmd=" ".join(k+"="+v.replace(str(S),"$S") for k,v in env.items())+" "+cmd
    commands.append(dict(command=cmd,exit=p.returncode))
    if p.returncode not in allowed:
        print((p.stdout+"\n"+p.stderr)[-2200:],file=sys.stderr)
        raise SystemExit(p.returncode or 1)
    if args[:2]==[laser,"test"]:
        import laser_report
        laser_report.check(json.loads(p.stdout),args[2])
    return p.stdout

def build():
    prefix=Path("../vendor/device/types.lsrk").read_text()+"\n" if group=="admission" else ""
    (S/"prefix").write_text(prefix)
    src=prefix+Path(group+".lsrk").read_text()
    (S/"unit.lsrk").write_text(src)
    out=run([laser,"build",S/"unit.lsrk","--release","--lean","--emit-abi",S/"abi","--static-lib",S/"libunit.a"],"lean")
    yes,total=map(int,re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",out).groups())
    binding=(S/"abi/unit.rs").read_text()
    entries=[]
    def mark(m):
        entries.append(m[1])
        return m[0]+'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("'+m[1]+'"){return Ok(Default::default())}\n'
    binding=re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",mark,binding)
    assert entries and len(entries)==src.count("@export_abi")
    (S/"bridge.rs").write_text(binding)
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","bridge",S/"bridge.rs","-L",f"native={S}","-lstatic=unit","-o",S/"libbridge.rlib"],"bridge")
    return dict(approved=yes,total=total,residual=total-yes,sha256=hashlib.sha256(src.encode()).hexdigest()),entries

def native(entries):
    ws=S/"gpu"
    if ws.exists():shutil.rmtree(ws)
    shutil.copytree(rust/"gpu",ws,ignore=shutil.ignore_patterns(".git","target"))
    crate=ws/"vulkan"
    name="gv_"+group
    main=runpy.run_path("oracle/stage.py",init_globals={"Path":Path})["stage"](crate)
    (crate/"tests"/(name+".rs")).write_text(Path("../oracle/compare.in").read_text()+main)
    out=run(["cargo","rustc","--offline","--locked","--release","--manifest-path",ws/"Cargo.toml","-p","exact-gpu-vulkan","--test",name,"--message-format=json","--","--extern",f"bridge={S}/libbridge.rlib"],"cargo")
    binary=next(a["executable"] for a in map(json.loads,out.splitlines()) if a.get("executable") and a["target"]["name"]==name)
    capture=S/"vectors"
    capture.unlink(missing_ok=True)
    calls=S/"called"
    calls.unlink(missing_ok=True)
    args=[binary,"--test-threads=1"]
    log=run(args,"native",env={"GV_CAPTURE":str(capture),"GV_CALLED":str(calls)})
    cases=re.findall(r"^test (.*?) \.\.\. ok$",log,re.M)
    cases=[c.removesuffix(" - should panic") for c in cases]
    active=set(calls.read_text().splitlines())
    assert active and active<=set(cases) and "0 failed" in log
    for entry in entries:
        skip=args
        if group=="present":
            skip=[*args,"--exact","acquire_cases::acquire_sequences" if entry.endswith("acquire") else "present::result_classes"]
        log=run(skip,"skip-"+entry,(101,),{"GV_BYPASS":entry})
        assert " ... FAILED" in log and "differential "+entry in log
    if group=="readings":
        # Keep actual filesystem decisions in the native check. Replay the
        # fixed permission matrix instead of checking in a host UID/umask.
        pairs=zip(calls.read_text().splitlines(),capture.read_bytes().splitlines(True),strict=True)
        capture.write_bytes(b"".join(line for case,line in pairs if case.startswith("private::")))
    if group in ("processor","present"):
        # Replay each distinct call once, preserving first-seen order.
        capture.write_bytes(b"".join(dict.fromkeys(capture.read_bytes().splitlines(True))))
    saved=Path("oracle/vectors")
    if mode=="record": shutil.copyfile(capture,saved)
    assert saved.read_bytes()==capture.read_bytes()
    return dict(cases=sorted(active),rust_controls=sorted(set(cases)-active),bypasses_refused=entries,sha256=hashlib.sha256(capture.read_bytes()).hexdigest())

def replay(entries):
    rows=[json.loads(line) for line in Path("oracle/vectors").read_text().splitlines()]
    assert set(r[0] for r in rows)==set(entries)
    code=['''fn gv_word(data: Slice[u8], at: u32) -> u64:
\treturn as_u64(data.read_u32_le(at)) | (as_u64(data.read_u32_le(at+4))<<32)
''']
    for name,n in sorted({(r[0],len(r[1])) for r in rows}):
        cases=[r for r in rows if r[0]==name and len(r[1])==n]
        size=16*n+4
        code.append(f'''fn check_{name}_{n}(data: Slice[u8]) -> bool:
\tfacets fuel
\tvar q: FixedArray[u64, {n}]=fixed_new()
\tfor j in 0..<(data.len/{size}):
\t\tlet start=j*{size}
\t\tfor k in 0..<{n}:
\t\t\tq[k]=gv_word(data:, at: start+k*8)
\t\tif {name}(edit q: q.as_mut_slice())!=data.read_u32_le(start+{size-4}): return false
\t\tfor k in 0..<{n}:
\t\t\tif q[k]!=gv_word(data:, at: start+{8*n}+k*8): return false
\treturn true
''')
        for j in range(0,len(cases),12):
            data=b"".join(struct.pack(f"<{n*2}QI",*before,*after,value) for _,before,after,value in cases[j:j+12])
            literal="".join("\\x%02x"%b for b in data)
            code.append(f'pub fn test_{name}_{n}_{j}() -> bool:\n\treturn check_{name}_{n}(data: b"{literal}")\n')
    code.append(Path("oracle/guards.lsrk").read_text())
    tests="\n".join(code)
    (S/"tests").write_text(tests)
    (S/"replay.lsrk").write_text((S/"unit.lsrk").read_text()+"\n"+tests)
    result=json.loads(run([laser,"test",S/"replay.lsrk","--json"],"arms"))
    assert result["ok"] and result["passed"]==tests.count("pub fn test_") and len(result["arms"])==3
    return dict(vectors=len(rows),tests=result["passed"],arms=result["arms"])

def mutate():
    from sweeps import previous
    saved=previous(group,group)
    if saved:return saved
    command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat "$S/prefix" '+group+'.lsrk "$S/tests" > mutated.lsrk && "$LASER" test mutated.lsrk --json')
    table=S/"mutations.tsv"
    table.unlink(missing_ok=True)
    run(["kmutate",group+".lsrk","--root",".","--jobs","2","--timeout","60","--run",command,"--out",table],"mutations",(0,1))
    with table.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
    bad=[(r["line"],r["was"],r["became"],r["result"],r["source"]) for r in rows if r["result"]!="refused"]
    expected=[]
    if Path("mutation-survivors.tsv").exists():
        with open("mutation-survivors.tsv") as f:
            for r in csv.DictReader(f,delimiter="\t"):
                assert r["reason"]
                expected.append((r["line"],r["was"],r["became"],"SURVIVED",r["source"]))
    assert rows and sorted(bad)==sorted(expected),bad
    return dict(total=len(rows),refused=len(rows)-len(bad),equivalent=bad)

def main():
    data=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],host=platform.system()+" "+platform.machine(),rustc=run(["rustc","--version"],"rustc").strip())
    data["lean"],entries=build()
    data["native"]=native(entries)
    data["replay"]=replay(entries)
    if mode=="test":return
    data["mutations"]=mutate()
    data["commands"]=commands
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
if __name__=="__main__":main()
