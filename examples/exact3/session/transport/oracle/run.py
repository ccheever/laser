import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
from render import replay
from portable import stage, focused, wasm
from sweeps import verify, sha

root=Path.cwd()
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
dest=target/"transport_k"
if "replay-calls" in sys.argv: dest=target/"transport_frozen"
if "replay" in sys.argv: dest=target/os.environ.get("SES_REPLAY_DEST","transport_mutation")
dest.mkdir(exist_ok=True)
laser=os.environ["LASER"]
tree=Path(os.environ["RUST_TREE"] or dest/"absent-rust").resolve()
mode=sys.argv[1] if len(sys.argv)>1 else "all"
os.environ.update(CARGO_PROFILE_DEV_DEBUG="0",CARGO_PROFILE_TEST_DEBUG="0",CARGO_NET_OFFLINE="true")
report={"host":platform.platform(),"rust_pin":os.environ["EXACT3_PIN"],
        "rustc":subprocess.check_output(["rustc","--version"],text=True).strip(),
        "compiler":subprocess.check_output([laser,"--version"],text=True).strip()}
report["compiler_pin"]=re.search(r"git=(\w+)",report["compiler"])[1]
assert report["compiler_pin"]==os.environ["K_PIN"]
report["compiler_sha256"]=sha(shutil.which(laser))
phase="rung1"


def run(*cmd,cwd=root,check=True):
    command=shlex.join(map(str,cmd)).replace(laser,"$LASER").replace(str(dest),"$BUILD")
    command=command.replace(str(tree),"$RUST_TREE").replace(str(target),"$TARGET")
    report.setdefault(phase,{}).setdefault("commands",[]).append(command)
    p=subprocess.run(cmd,cwd=cwd,text=True,capture_output=True)
    if p.returncode and check:
        print(command,p.stdout[-1500:],p.stderr[-2000:],flush=True)
        raise RuntimeError(command)
    return p


def reference():
    # Build just the unchanged module and its sole crate-local dependency.
    src=tree/"session/src"
    digest=(src/"lib.rs").read_text().split("pub(crate) fn digest(",1)[1].split("\n}",1)[0]
    shutil.copyfile(src/"directories.rs",dest/"directories.rs")
    lib=dest/"reference.rs"
    lib.write_text("mod directories; pub use directories::*;\npub(crate) fn digest("+digest+"\n}\n")
    with lib.open("a") as out:
        out.write(Path("oracle/paths_api.rs").read_text())
        original=(src/"directories.rs").read_text()
        body=original.split("fn canonical_destination(path: &Path) -> io::Result<PathBuf> {",1)[1].split("\n}",1)[0]
        assert body.count("prefix.canonicalize()")==1
        out.write("\nuse std::{io,path::Component};\npub fn walk(path: &Path, lookup: impl Fn(&Path) -> io::Result<PathBuf>) -> io::Result<PathBuf> {")
        out.write(body.replace("prefix.canonicalize()","lookup(prefix)")+"\n}\n")
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=exact_session",lib,
        "-o",dest/"libreference.rlib")
    run("rustc","--edition=2021","oracle/paths.rs","--extern",f"exact_session={dest}/libreference.rlib",
        "-o",dest/"paths")
    data=run(dest/"paths",cwd=dest).stdout
    frozen=Path("oracle/paths.txt")
    assert data==frozen.read_text()
    report[phase]["path_vectors"]=len(data.splitlines())+1


def main():
    global phase
    if mode not in ("replay","replay-calls"):
        report["sweeps"]=verify()
        helpers=[Path("check.sh"),Path("environment.sh"),*Path("oracle").rglob("*"),
                 *Path("vendor/host/oracle").rglob("*")]
        report["harness_sha256"]={str(p):sha(p) for p in sorted(helpers)
                                  if p.suffix in (".rs",".py",".js",".sh",".lsrk")}
        for f in sorted(Path("vendor/host").rglob("*.lsrk")):
            original=Path("../host")/f.relative_to("vendor/host")
            if Path("../host").exists():
                assert f.read_bytes()==original.read_bytes(),f
            report.setdefault("host_vendor",{})[str(f)]=sha(f)
    source=stage(dest,report)
    impl=dest/"transport.lsrk"
    impl.write_text(source)
    if mode=="replay-calls":
        from harvest import replay_capture
        rows=[json.loads(line) for line in Path("oracle/calls.jsonl").read_text().splitlines()]
        (dest/"harvest.json").write_text(json.dumps(rows))
        (dest/"suite.lsrk").write_text(source+replay())
        phase="rung2"
        report[phase]={}
        report[phase]["capture_replay"]=replay_capture(run,dest,laser)
        store(dest/"replay.json")
        return
    if mode!="replay":
        for arch in ("native64","wasm32"):
            v=json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json").stdout)
            assert v["ok"] and v["lean_certify_ok"]
            a=v["lean_approved_sites"]
            report[phase][arch]=dict(approved=a,residual=v["lean_total_sites"]-a)
        # Build executable imports in the normal module graph. The native
        # owner backend only accepts dependencies containing records, so
        # emit its private methods separately with their two local helpers.
        run(laser,"build",impl,"--lean","--release","--emit-abi",dest,"--static-lib",dest/"libtransport.a")
        native=dest/"native"
        native.mkdir(exist_ok=True)
        shutil.copyfile(dest/"types.lsrk",native/"types.lsrk")
        entry=native/"line.lsrk"
        names=['from "types.lsrk" import SesRequest, SesCompletion, SesClient']
        text=(dest/"text.lsrk").read_text().replace("@export_abi\n","").replace("pub fn ","fn ")
        delivered=source[source.index("fn ses_transport_delivered("):].split("\n\n",1)[0]
        owner=source[source.index("fn ses_client_attach("):source.index("@export_abi\npub fn ses_client_info")]
        entry.write_text("\n".join(names+[text,delivered,owner]))
        run(laser,"build",entry,"--owner","SesTransportLine","--lean","--release","--emit-abi",native,"--static-lib",dest/"libline.a")
        with (dest/"transport.rs").open("a") as out:
            bindings=(native/"line.rs").read_text()
            out.write("\n"+bindings[bindings.index("pub mod host {"):])
        from registry import build_frame,check_timing
        build_frame(run,dest,laser)
        report[phase]["host_timing"]=check_timing(run,dest,laser)
        run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"transport.wasm")
    phase="rung2"
    if mode not in ("replay","k-only"):
        reference()
        from measure import measure
        if mode=="bench":
            phase="bench"
            report.setdefault(phase,{}).update(measure(run,dest,True))
            store(dest/"bench.json")
            return
        report[phase].update(measure(run,dest,False))
    tests=replay()
    suite=dest/"suite.lsrk"
    suite.write_text(source+tests)
    stats=json.loads(run(laser,"test",suite,"--json").stdout)
    assert stats["ok"] and stats["passed"]==tests.count("pub fn test_")
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert [entry["status"] for entry in stats["entries"]]==["complete"]
    print(stats["passed"],stats["arms"],flush=True)
    if mode=="replay": return
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",dest/"suite.wasm")
    n=int(run("node","oracle/wasm.js",dest/"suite.wasm").stdout)
    assert n==stats["passed"]
    report[phase].update(wasm=n,passed=n,arms=stats["arms"],
                         replay_sha256=hashlib.sha256(tests.encode()).hexdigest())
    rejected=[]
    quick=0
    files=[Path(n) for n in Path("sources.order").read_text().split() if not n.startswith("vendor/")]
    for f in files:
        assert wasm(run,laser,dest,source+focused(tests,f.stem)),f
    for seed in Path("oracle/seeds.tsv").read_text().splitlines():
        old,new=seed.split("\t")
        assert old in source
        changed=source.replace(old,new,1)
        file=next(f.stem for f in files if old in f.read_text())
        if not wasm(run,laser,dest,changed+focused(tests,file)):
            quick+=1
        else:
            mutant=dest/"mutant.lsrk"
            mutant.write_text(changed+tests)
            p=run(laser,"test",mutant,"--json",check=False)
            result=json.loads(p.stdout)
            assert p.returncode==1 and result["failed"] and not result["entry_errors"],seed
            assert [e["status"] for e in result["entries"]]==["complete"]
        rejected.append(seed)
    report[phase].update(rejected=rejected,fast_rejected=quick)
    print(len(rejected),"targeted faults rejected,",quick,"on focused wasm32",flush=True)
    if mode=="k-only":
        print(json.dumps(report,indent=2))
        return
    if mode=="differential":
        store(dest/"portable.json")
        return
    work=integrate()
    store(dest/"evidence.json")
    print("Differential passed", work, "unfiltered rung 3 passed",report["rung3"]["ok"])
    if not work: raise SystemExit(1)


def store(path):
    path.write_text(json.dumps(report,indent=2)+"\n")
    print("Wrote",path,flush=True)


def integrate():
    global phase
    from integration import prepare, integration, compare, configure, check_gate
    work=prepare(tree,target)
    with tempfile.TemporaryDirectory(prefix="",dir=target.parent) as tmp:
        os.environ["TMPDIR"]=tmp
        configure(os.environ,Path(tmp))
        from harvest import capture, replay_capture
        phase="rung2"
        run("cargo","build","--offline","--locked","-p","exact-cli","--bins",cwd=work)
        os.environ["EXACT_SESSION_TEST_PREBUILT"]="1"
        report[phase]["harvest"]=capture(run,work,dest)
        report[phase]["capture_replay"]=replay_capture(run,dest,laser)
        for phase in ("stock","rung3"):
            section=report.setdefault(phase,{})
            integration(run,work,dest,section,phase=="rung3")
            store(dest/"integration.json")
        from registry import build_registry,check_registry
        build_registry(run,dest,laser)
        registry_ok=check_registry(run,work,dest,report["rung3"])
        from witness import installed
        report["rung3"]["directory_entries"]=installed(run,work,dest)
    report["differential_ok"]=compare(report) and registry_ok
    report["rung3"]["ok"] &= report["stock"]["ok"] and report["differential_ok"]
    if report["differential_ok"]:
        report["gate_controls"]=check_gate(report)
    return report["differential_ok"]



if __name__=="__main__":
    main()
