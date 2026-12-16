"""Supplement the transport run with the host group's K lease implementation."""
import json
import os
from pathlib import Path
import re
import runpy
import shutil
from counts import totals


def build_registry(run,dest,laser):
    host=Path("vendor/host")
    files=sorted(p for p in Path("vendor/base").glob("*.lsrk") if p.stem!="checksum")
    files+=sorted((host/"vendor").rglob("*.lsrk"))+sorted(host.glob("*.lsrk"))
    chunks=[]
    for f in files:
        src=re.sub(r"(?m)^from .*\n","",f.read_text()).replace("pub record ","record ")
        if f.name!="lease.lsrk":
            # Share one linker namespace with transport's public base routines.
            src=src.replace("@export_abi\n","").replace("pub fn ","fn ")
        chunks.append(src)
    impl=dest/"registry.lsrk"
    impl.write_text("\n".join(chunks))
    run(laser,"build",impl,"--lean","--release","--emit-abi",dest,
        "--static-lib",dest/"libregistry.a")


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
