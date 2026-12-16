"""Exercise ordinary imports and build the same operations for a native owner."""
import hashlib
from pathlib import Path


def stage(c):
    shared=c.types.parent/"shared"
    for name in ("plan_ref_types.lsrk","plan_ref.lsrk"):
        dst=c.work/name
        if not dst.exists(): dst.write_bytes((shared/name).read_bytes())
    source=Path("plan_store.lsrk").read_text()
    (c.work/"client.lsrk").write_text(source+Path("oracle/plan_store.lsrk").read_text())
    return source


def build(c):
    source=stage(c)
    # Native owners allow declaration imports only. Use the lead's
    # operations verbatim and retain their record import exactly once.
    body=(c.work/"plan_ref.lsrk").read_text()+"\n"+source[source.index("// One table"):]
    (c.work/"holder.lsrk").write_text(body)
    c.evidence["plan_sha256"]={name:hashlib.sha256((c.work/name).read_bytes()).hexdigest()
        for name in ("plan_ref_types.lsrk","plan_ref.lsrk","holder.lsrk","client.lsrk")}
    c.run(1,c.laser,"check","client.lsrk")
    c.run(1,c.laser,"build","holder.lsrk","--release","--lean","--owner","CpLinksPlans",
          "--symbol-prefix","cpl_","--emit-abi","plans","--static-lib","abi/libplans.a")


def replay(c,full):
    stage(c)
    c.run(2,c.laser,"test","client.lsrk","--json",group="plan_store")
    count=c.rungs["2"][-1]["passed"]
    if not full: return
    c.run(1,c.laser,"build","client.lsrk","--release","--lean","--target=wasm32","-o","holders.wasm")
    n=int(c.run(2,"node",c.root/"oracle/wasm.js","holders.wasm","--holders"))
    assert n==count
    c.rungs["2"][-1].update(passed=n,tests=count,group="plan_store")
