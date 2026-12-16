"""Build the vendored host reply reader and supplemental lease registry."""
import json
import os
from pathlib import Path
import re
import runpy
import shutil
from counts import totals


def build_host(run,dest,laser,name):
    host=Path("vendor/host")
    files=sorted(p for p in Path("vendor/base").glob("*.lsrk") if p.stem!="checksum")
    files+=sorted((host/"vendor").rglob("*.lsrk"))+sorted(host.glob("*.lsrk"))
    chunks=[]
    for f in files:
        src=re.sub(r"(?m)^from .*\n","",f.read_text()).replace("pub record ","record ")
        if name!="registry" or f.name!="lease.lsrk":
            # Share one linker namespace with transport's public base routines.
            src=src.replace("@export_abi\n","").replace("pub fn ","fn ")
        if name=="frame" and f.name=="lib.lsrk":
            for entry in ("host_receive","host_problem"):
                assert src.count("fn "+entry+"(")==1
                src=src.replace("fn "+entry+"(","pub fn "+entry+"(")
        chunks.append(src)
    impl=dest/f"{name}.lsrk"
    impl.write_text("\n".join(chunks))
    run(laser,"build",impl,"--lean","--release","--emit-abi",dest,
        "--static-lib",dest/f"lib{name}.a")


def build_registry(run,dest,laser):
    build_host(run,dest,laser,"registry")


def build_frame(run,dest,laser):
    build_host(run,dest,laser,"frame")
    with (dest/"transport.rs").open("a") as out:
        out.write("\nmod frame {\n"+(dest/"frame.rs").read_text()+"\n}\n")
        out.write("pub use frame::{host_receive,host_problem};\n")


def check_timing(run,dest,laser):
    suite=dest/"timing.lsrk"
    suite.write_text((dest/"frame.lsrk").read_text()+Path("oracle/timing.lsrk").read_text())
    stats=json.loads(run(laser,"test",suite,"--json").stdout)
    assert stats["ok"] and stats["passed"]==1
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return dict(passed=stats["passed"],arms=stats["arms"])


def check_registry(run,work,dest,section):
    host=Path("vendor/host").resolve()
    src=(work/"session/host/src/lease.rs").read_text()
    cwd=Path.cwd()
    try:
        os.chdir(host)
        lease=runpy.run_path("oracle/adapter/integrate.py")["lease"](src)
    finally:
        os.chdir(cwd)
    # This additional target uses the same linked Client and the original
    # leases.rs. Only its registry import resolves to the host K adapter.
    crate=work/"session"
    target=dest/"lease_tests"
    target.mkdir(exist_ok=True)
    (target/"main.rs").write_text('''extern crate self as exact_session_host;
pub mod lease;
mod k;
mod leases;
''')
    (target/"lease.rs").write_text(lease)
    shutil.copyfile(dest/"registry.rs",target/"k.rs")
    shutil.copyfile(crate/"tests/leases.rs",target/"leases.rs")
    result=run("cargo","test","--offline","--locked","-p","exact-session",
               "--test","leases","--no-run","--message-format=json",cwd=work)
    products={}
    libs=set()
    for raw in result.stdout.splitlines():
        item=json.loads(raw)
        for name in item.get("filenames",[]):
            libs.add(str(Path(name).parent))
            if name.endswith(".rlib"):
                products[item["target"]["name"]]=name
    # Match the binary discovery code in leases.rs. This target links the
    # exact cargo artifacts including the client overlay and no registry shim
    # from the original host crate is in scope in the test module.
    exe=dest.parent/"debug/examples/transport_registry"
    flags=["-Ldependency="+p for p in sorted(libs)]
    for name in ("serde","serde_json","exact_session"):
        flags+=["--extern",name+"="+products[name]]
    os.environ["CARGO_MANIFEST_DIR"]=str(crate)
    args=target/"artifacts.args"
    args.write_text("\n".join(flags)+"\n")
    run("rustc","--edition=2021","--test",target/"main.rs","@"+str(args),"-o",exe,
        f"-Lnative={dest}","-lstatic=registry")
    p=run(exe,"--include-ignored","--test-threads=1",cwd=crate,check=False)
    stats=totals(p.stdout)
    stats["exit"]=p.returncode
    stats["cases"]=re.findall(r"^test (\S+) \.\.\. ok$",p.stdout,re.M)
    if p.returncode: stats["output"]=p.stdout+p.stderr
    section["registry"]=stats
    print("With K registry",stats,flush=True)
    return bool(stats["passed"] and not p.returncode)
