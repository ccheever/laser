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

root=Path.cwd()
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
dest=target/"transport_k"
if "replay-calls" in sys.argv: dest=target/"transport_frozen"
if "replay" in sys.argv: dest=target/os.environ.get("SES_REPLAY_DEST","transport_mutation")
dest.mkdir(exist_ok=True)
laser=os.environ["LASER"]
tree=Path(os.environ["RUST_TREE"]).resolve()
mode=sys.argv[1] if len(sys.argv)>1 else "all"
os.environ.update(CARGO_PROFILE_DEV_DEBUG="0",CARGO_PROFILE_TEST_DEBUG="0",CARGO_NET_OFFLINE="true")
report={"host":platform.platform(),"rust_pin":os.environ["EXACT3_PIN"],
        "rustc":subprocess.check_output(["rustc","--version"],text=True).strip(),
        "compiler":subprocess.check_output([laser,"--version"],text=True).strip()}
report["compiler_pin"]=re.search(r"git=(\w+)",report["compiler"])[1]
assert report["compiler_pin"]==os.environ["K_PIN"]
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


def stage():
    imports=[]
    shutil.copyfile(Path(os.environ.get("SES_TYPES","../types.lsrk")),dest/"types.lsrk")
    shared=Path(os.environ.get("SES_SHARED","../shared"))
    bodies=[]
    for f in Path("sources.order").read_text().splitlines():
        if f.startswith("vendor/"): continue
        for line in Path(f).read_text().splitlines():
            if line.startswith('from "../shared/'):
                name=Path(line.split('"')[1]).name
                shutil.copyfile(shared/name,dest/name)
                line=line.replace("../shared/","")
            (imports if line.startswith("from ") else bodies).append(line)
    for f in Path("vendor/base").glob("*.lsrk"):
        if mode!="replay":
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert f.read_bytes()==(snapshot/f.name).read_bytes()
            report.setdefault("base",{})[f.name]=snapshot.name
            print(f.name,"matches base",snapshot.name,flush=True)
        shutil.copyfile(f,dest/f.name)
    return "\n".join(imports+bodies)+"\n"


def main():
    global phase
    source=stage()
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
        run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"transport.wasm")
    phase="rung2"
    if mode not in ("replay","k-only"):
        reference()
        from measure import measure
        if mode=="bench":
            phase="bench"
            report.setdefault(phase,{}).update(measure(run,dest,True))
            Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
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
    for seed in Path("oracle/seeds.tsv").read_text().splitlines():
        old,new=seed.split("\t")
        assert old in source
        mutant=dest/"mutant.lsrk"
        mutant.write_text(source.replace(old,new,1)+tests)
        p=run(laser,"test",mutant,"--json",check=False)
        assert p.returncode and json.loads(p.stdout)["failed"],(seed,p.stdout[-200:],p.stderr[-300:])
        rejected.append(seed)
    report[phase]["rejected"]=rejected
    if mode=="k-only":
        print(json.dumps(report,indent=2))
        return
    if mode=="differential":
        store(dest/"portable.json")
        return
    work=integrate()
    store(Path("evidence.json"))
    if not work: raise SystemExit(1)


def store(path):
    path.write_text(json.dumps(report,indent=2)+"\n")


def integrate():
    global phase
    from integration import prepare, integration, compare, configure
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
    return compare(report) and registry_ok



if __name__=="__main__":
    main()
