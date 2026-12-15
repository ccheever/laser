"""Run original mesh tests in a disposable workspace with the K seal entry."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import json
import hashlib
sys.path.insert(0,"oracle")
from integration import summarize


def record(report,build):
    pin=os.getenv("K_PIN") or os.environ["LASER_PIN"]
    def digest(path):
        return hashlib.sha256(path.read_bytes()).hexdigest()
    data=dict(exact3=os.environ["EXACT3_PIN"],compiler=pin,
              source_sha256=digest(build/"mesh.lsrk"),
              adapter_sha256=digest(Path("mesh/oracle/adapter/seal.rs")),
              binding_sha256=digest(build/"abi/mesh.rs"),
              object_sha256=digest(build/"mesh.o"),results=report)
    (build/"integration.json").write_text(json.dumps(data,indent=2)+"\n")


def install(src,alias="mesh_bridge"):
    text=src.read_text()
    text=text[:text.index("impl Data for TriMesh3D")]+text[text.index("/// TwoSum"):]
    text=text.replace("pub struct TriMesh3D {","pub struct TriMesh3D {\n    pub(super) store: Vec<u32>,")
    start=text.index("impl TriMesh3D {\n    /// Front faces")
    end=text.index("    // The shared endpoints",start)
    bridge=Path("mesh/oracle/adapter/seal.rs").read_text().replace("use mesh_bridge as k;",f"use {alias} as k;")
    src.write_text(text[:start]+bridge+"\nimpl TriMesh3D {\n"+text[end:])
    # A transient source patch may have ghost triangles that cannot be
    # sealed as a regular mesh. Only its topology is visible to Data.
    patch=src.with_name("source_mesh.rs")
    anchor="        let mut mesh = Self {"
    assert patch.read_text().count(anchor)==1
    patch.write_text(patch.read_text().replace(anchor,anchor+"""
            store: {
                let mut words=vec![0;11];
                words[0]=vertices.len().try_into().unwrap();
                words[1]=triangles.len().try_into().unwrap();
                for v in &vertices {words.extend([v.x.to_bits(),v.y.to_bits(),v.z.to_bits()]);}
                words.extend(triangles.iter().flatten());
                words
            },"""))

def execute(game,build):
    work=build/"integrated"
    if work.exists():
        shutil.rmtree(work)
    shutil.copytree(game,work/"game",symlinks=True,ignore=shutil.ignore_patterns("target"))
    for name in ("apple","android","gpu"):
        (work/name).symlink_to(game.parent/name,target_is_directory=True)
    crate=work/"game/physics/3d"
    install(crate/"src/geometry/mesh.rs")
    for p in (crate/"tests").rglob("*"):
        if p.is_file():
            assert p.read_bytes()==(game.parent/p.relative_to(work)).read_bytes()
    flags=f"-Ldependency={build} --extern mesh_bridge={build}/libmesh_bridge.rlib"
    env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,CARGO_PROFILE_DEV_DEBUG="0")
    report={}
    for target,args in [
        ("unit",["--lib","--","--include-ignored","--test-threads=1",
                 "geometry::mesh::compatibility::","geometry::poly::seam_tests::","geometry_corpus::meshes::"]),
        ("integration",["--test","mesh_saves","--test","interior_edges","--","--test-threads=1"])]:
        cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-game-physics-3d",*args]
        log=build/("mesh-"+target+".log")
        with log.open("w") as stream:
            p=subprocess.run(cmd,env=env,cwd=work/"game",stdout=stream,stderr=subprocess.STDOUT)
        result=summarize(log.read_text(),[dict(command=cmd,exit=p.returncode)])
        report[target]=result
        print(target,p.returncode,result["totals"],flush=True)
        record(report,build)
    return report

if __name__=="__main__":
    results=execute(Path(os.environ["RUST_TREE"])/"game",Path(os.environ["P3_BUILD"]))
    sys.exit(int(any(r["exit"] for r in results.values())))
