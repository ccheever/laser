import os
from pathlib import Path
import shutil
import subprocess
import workspace as ws

def overlay(out):
    ws.OUT=out
    work=ws.mirror("scene_adapter")
    src=work/"layout/api/src"
    adapt(src)
    for test in (ws.RUST/"layout/api/tests").rglob("*.rs"):
        assert test.read_bytes()==(work/test.relative_to(ws.RUST)).read_bytes()
    return work

def adapt(src):
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod scene_wire;\n")
    shutil.copyfile("oracle/adapter/wire.rs",src/"scene_wire.rs")
    p=src/"receipt.rs"
    s=ws.method(p.read_text(),"from",body="""
        let mut words=[0;15];
        assert!(scene_k::la_scene_geometry(&crate::scene_wire::row(f,0),&mut words).unwrap());
        crate::scene_wire::geometry(&words)
    """)
    s=s[:s.index("fn key(f: &Fragment)")]+s[s.index("#[derive(Clone, Debug, Default, PartialEq, Eq)]"):]
    s=s[:s.index("#[derive(Clone, Copy)]\nstruct Visit")]+s[s.index("#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct SceneModel"):s.index("pub fn apply_receipt(")]+Path("oracle/adapter/receipt.rs").read_text()+s[s.index("#[cfg(test)]\nmod tests"):]
    p.write_text(s)
    for name in ["canonical","canonical_bytes","interim"]:
        file=Path("oracle/adapter")/(name+".rs")
        if file.exists():
            p=src/file.name
            s=p.read_text()
            if name=="canonical":
                s=s[:s.index("struct Table")]
            if name=="canonical_bytes":
                s=s[:s.index("trait Encode")]
            if name=="interim":
                s=s[:s.index("impl ConstraintSpace")]+s[s.index("pub struct PublishedBox"):s.index("pub struct InterimJob")]
            p.write_text(s+file.read_text())
def integrate(out,bindings,partial=False):
    work=overlay(out)
    version=subprocess.check_output(["rustc","-vV"], text=True)
    host=next(line.split()[1] for line in version.splitlines() if line.startswith("host:"))
    key="CARGO_TARGET_"+host.upper().replace("-","_")+"_RUSTFLAGS"
    env={key:bindings,"RUSTDOCFLAGS":bindings}
    if partial:
        return ws.suite(work,"exact-layout","--lib","--test","receipts","--test","interim","--test","fields",env=env)
    from compile import wasm_flags
    env["CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS"]=wasm_flags(out)
    return [ws.suite(work,p,"--","--include-ignored",env=env) for p in ["exact-layout","exact-layout-flex"]]
