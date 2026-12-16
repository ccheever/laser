import json, os, platform, re, statistics, shlex, shutil, subprocess, sys
from pathlib import Path
from render import replay

env=os.environ
mode=sys.argv[1] if len(sys.argv)>1 else "all"
target=Path(env["CARGO_TARGET_DIR"]).resolve()
dest=target/("inspect_"+mode)
dest.mkdir(exist_ok=True)
tree=Path(env.get("RUST_TREE","")).resolve()
laser=env["LASER"]
report={"host":platform.platform(),"compiler_pin":env["K_PIN"],"rust_pin":env["EXACT3_PIN"]}
phase="rung1"


def run(*args,cwd=dest,data=None,negative=False):
    cmd=shlex.join(map(str,args)).replace(str(Path.cwd()),"$GROUP").replace(str(Path("../../base").resolve()),"$BASE").replace(laser,"$LASER").replace(str(dest),"$BUILD").replace(str(tree),"$RUST_TREE")
    if args[0]=="rustc" and "--extern" in args:
        cmd=cmd.split(" --extern")[0]+" $CARGO_ARTIFACT_FLAGS"
    report.setdefault(phase,{}).setdefault("commands",[]).append(cmd)
    print(cmd,flush=True)
    p=subprocess.run(args,cwd=cwd,capture_output=True,text=True,input=data)
    if (p.returncode!=0)!=negative:
        print(p.stdout[-2000:],p.stderr[-2500:],flush=True)
        raise RuntimeError(cmd)
    return p.stdout


def stage():
    rows=Path("vendor/contract/development.lsrk").read_text()
    assert rows.replace("pub fn ","fn ").replace('"shared.lsrk"','"contract/shared.lsrk"')==Path("table_rows.lsrk").read_text()
    shutil.copyfile(env.get("SES_TYPES","../types.lsrk"),dest/"types.lsrk")
    shutil.copyfile("inspect_model.lsrk",dest/"inspect_model.lsrk")
    imports={}
    body=[]
    order=Path("sources.order").read_text().splitlines()
    # The checkpoint is already borrowed from the transport owner. Pull
    # the byte copy shared with its checkpoint reader into a solo build.
    transport=Path("vendor/transport/client.lsrk").read_text()
    start=transport.index("fn ses_transport_copy(")
    body.append(transport[start:transport.index("\n\n",start)])
    for name in order:
        f=Path(name)
        if name.startswith("vendor/studio/"):
            shutil.copyfile(f,dest/f.name)
            continue
        if name.startswith("vendor/base/"):
            if mode!="replay":
                latest=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
                assert f.read_bytes()==(latest/f.name).read_bytes()
                print(f,latest.name)
                report.setdefault("base",{})[f.name]=latest.name
            # identity_quote needs the same private base_emit as the session root.
            body.extend(re.sub(r"^(  )+",lambda m:"\t"*(len(m[0])//2),line) for line in f.read_text().splitlines() if not line.startswith("from ") and line!="@export_abi")
            continue
        for line in f.read_text().splitlines():
            if name.startswith("vendor/transport/") and line=="@export_abi": continue
            if line.startswith("from "):
                file,names=line.split(" import ")
                # Archive already inlines the Studio provider in the joined library.
                if file=='from "archive.lsrk"': file='from "board.lsrk"'
                imports.setdefault(file,[]).extend(names.split(", "))
            else:
                body.append(line)
    imports=[f+" import "+", ".join(dict.fromkeys(names)) for f,names in imports.items() if f in ('from "types.lsrk"','from "board.lsrk"','from "inspect_model.lsrk"')]
    return "\n".join(imports+body)+"\n"


def positions():
    # Private functions cannot be named through the public crate. Compile the
    # original item and closure verbatim, with the host's own field types.
    src=(tree/"session/src/lookup.rs").read_text()
    host=(tree/"session/host/src/lib.rs").read_text()
    def item(s,start):
        return s[s.index(start):s.index("\n}",s.index(start))+2]
    parsed=src[src.index("let mut parts = subject.address"):src.index("let nodes =")]
    prefix='fn provenance(address: &str)->Option<(u32,u32,&str)>{\n'
    (dest/"reference.rs").write_text("\n".join(x for x in item(host,"pub struct SourcePosition {").splitlines() if "#[serde" not in x)+"\n"+
        item(src,"fn position(")+"\n"+prefix+parsed.replace("subject.address","address")+"parsed\n}\n")
    shutil.copyfile("oracle/positions.rs",dest/"positions.rs")
    run("rustc","--edition=2021","-O","positions.rs","-L",".","-lstatic=inspect","-o","positions")
    cases=["","a","a:1","a:1:2",":0",":2:3","a::0","a:2:","a:bad:2","a:4:5:6",
           "a:+1:+2","a:4294967295:4294967295","a:4294967296:0","a:1:4294967296",
           "a:-1:2","a: 1","α:010","x:0:0","+:2:+","foo:18446744073709551616"]
    for file in ("interfaces_cli","hosts_cli","build_why","build_why_standalone","support/interfaces","support/walk"):
        text=(tree/f"session/tests/{file}.rs").read_text()
        cases.extend(re.findall(r'"([^"\n ]*\.contract(?::[0-9]+){0,2})"',text))
    cases=list(dict.fromkeys(cases))
    data="\n".join(cases)+"\n"
    rows=[json.loads(line) for line in run("./positions","vectors",data=data).splitlines()]
    assert len(rows)==2*len(cases)
    actual=[[s,*rows[i*2:i*2+2]] for i,s in enumerate(cases)]
    frozen=Path("oracle/positions.json")
    if mode=="capture": frozen.write_text(json.dumps(actual,ensure_ascii=False)+"\n")
    assert actual==json.loads(frozen.read_text())
    report[phase]["position_vectors"]=len(rows)
    if mode=="bench":
        pairs=[]
        for i in range(9):
            pair={}
            for name in (["rust","k"] if i%2==0 else ["k","rust"]):
                time,key=map(int,run("./positions",name,data=data).split())
                if pair: assert previous==key
                previous=key
                pair[name]=time
            pairs.append(pair)
        for name in ("rust","k"):
            t=subprocess.run([shutil.which("time"),"-l" if sys.platform=="darwin" else "-v","./positions",name],
                             cwd=dest,capture_output=True,input=data,text=True,check=True)
            if sys.platform=="darwin":
                rss=int(re.search(r"(\d+)\s+maximum resident",t.stderr)[1])
            else:
                rss=int(re.search(r"Maximum resident set size .*?:\s*(\d+)",t.stderr)[1])*1024
            report[phase][name+"_max_rss_bytes"]=rss
        report[phase]["median_ns"]={name:statistics.median(p[name] for p in pairs) for name in pairs[0]}
        report[phase].update(pairs_ns=pairs,calls_per_sample=len(rows)*5000,checksum=key)
        print(pairs)
    else:
        count=int(run("./positions","fuzz"))
        assert count>=1000000
        report[phase]["generated_per_position_entry"]=count


def main():
    global phase
    source=stage()
    Path(dest,"inspect.lsrk").write_text(source)
    if mode!="replay":
        run("python3",Path("../../base/refresh.py").resolve(),Path("vendor/base").resolve())
        report["compiler"]=run(laser,"--version").strip()
        assert "git="+env["K_PIN"] in report["compiler"]
        report["rustc"]=run("rustc","--version").strip()
        for arch in ["native64","wasm32"]:
            v=json.loads(run(laser,"verify","inspect.lsrk","--target="+arch,"--lean","--json"))
            assert v["ok"] and v["lean_certify_ok"]
            a=v["lean_approved_sites"]
            report[phase][arch]=dict(approved=a,residual=v["lean_total_sites"]-a)
        run(laser,"build","inspect.lsrk","--release","--lean","--emit-abi",".","--static-lib","libinspect.a")
        run(laser,"build","inspect.lsrk","--release","--lean","--target=wasm32","-o","inspect.wasm")
    phase="bench" if mode=="bench" else "rung2"
    if mode not in ("replay","k-only"):
        positions()
        if mode=="bench":
            Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
            return
    if mode not in ("k-only","replay"):
        run("rustc","--edition=2021","-O",Path("oracle/unicode.rs").resolve(),"-o","unicode")
        escape=run("./unicode")
        table=re.search(r'const identity_NONPRINT: Slice\[u8\]=b"([^"]+)"',source)[1]
        assert escape and escape==table
        report[phase]["debug_table_verified"]=True
    if mode=="capture":
        from reference import linked
        linked(run,tree,dest,report[phase],mode)
    tests=replay()
    (dest/"suite.lsrk").write_text(source+tests)
    stats=json.loads(run(laser,"test","suite.lsrk","--pilot-fuel","300000000","--json"))
    assert stats["ok"] and stats["passed"]==tests.count("pub fn test_"), (stats["passed"],tests.count("pub fn test_"))
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert [entry["status"] for entry in stats["entries"]]==["complete"]
    print(stats["passed"],stats["arms"],flush=True)
    if mode=="replay": return
    run(laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm")
    n=int(run("node",Path("oracle/wasm.js").resolve(),"suite.wasm"))
    assert n==stats["passed"]
    report[phase]["wasm"]=n
    if mode in ("k-only","capture"): return
    report[phase].update(tests=stats["passed"],arms=stats["arms"])
    for old,new in [('b"`; near names: "', 'b"`; Near names: "'),('b"  authored at "', 'b"  authoreD at "'),
                    ('b" keys "', 'b" keyS "'),("line<=4294967295","line<4294967295"),
                    ("found.matches>1","found.matches>2"),("node>4294967295","node>=4294967295"),
                    ('b"studio tick"','b"studio tock"')]:
        assert source.count(old)==1
        (dest/"fault.lsrk").write_text(source.replace(old,new)+tests)
        fault=json.loads(run(laser,"test","fault.lsrk","--pilot-fuel","300000000","--json",negative=True))
        assert fault["failed"]>0
        report[phase].setdefault("refused",[]).append(old)
    if mode not in ("replay","k-only","bench"):
        from reference import linked
        linked(run,tree,dest,report[phase],mode)
    from fingerprint import counts
    report[phase]["sweeps"]=counts()
    evidence=Path("evidence.json")
    evidence.write_text(json.dumps(report,indent=2)+"\n")
    if mode=="all":
        from integration import integrate
        phase="rung3"
        report[phase]={}
        try:
            ok=integrate(run,tree,dest,report[phase])
        finally:
            evidence.write_text(json.dumps(report,indent=2)+"\n")
        if not ok: raise SystemExit(1)


if __name__=="__main__":
    main()
