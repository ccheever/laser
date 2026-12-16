"""Use the K tree and transient source providers on the complete Cargo suites."""
import sys, os, json, hashlib, shutil, subprocess
from pathlib import Path
sys.path.insert(0,"oracle")
from check import build, game, evidence
from integration import copy_workspace, summarize
import project
from native import native

def install(src):
    project.install(src)
    tree=src/"tree.rs"
    text=tree.read_text()
    tests=text[text.index('#[cfg(test)]\n#[path = "../tests/unit/overlaps.rs"]'):]
    tree.write_text(Path("broad/oracle/adapter/tree.rs").read_text()+"\n"+tests)
    d=src/"geometry"
    # Only the projected physics-core exposes a packed hull constructor.
    # Save the regular client for the separate stock-core fault controls.
    query=d/"query_shapes.rs"
    normal=query.read_text()
    (build/"stock-client.rs").write_text(normal)
    frame=normal[normal.index("pub(crate) struct Frame("):normal.index("impl Geometry {")]
    frame=frame.replace("kg::p3_query_reach(","kg::p3_geo_query_extent(")
    packet=Path("geometry/oracle/adapter/packet.rs").read_text()
    query.write_text(normal[:normal.index("pub(crate) fn query_parts(")]+frame+packet+
                     normal[normal.index("#[cfg(all(test, debug_assertions))]"):])
    p=d/"source_mesh.rs"
    text=p.read_text()
    p.write_text(Path("terrain/oracle/adapter/source.rs").read_text()+text[text.index("#[cfg(test)]"):])
    p=d/"mod.rs"
    text=p.read_text()
    p.write_text(text[:text.index("pub(crate) fn source_contact(")]
                 +Path("terrain/oracle/adapter/contact.rs").read_text()+text[text.index("pub(crate) fn sweep_patch("):])
    body=src/"body.rs"
    s=body.read_text()
    helper=Path("bodies/oracle/adapter/body.rs").read_text()
    # Project the pose in the same way the bodies group does. Keep the
    # other body methods in Rust to isolate geometry.
    adapter=helper[:helper.index("pub(super) fn ks(")]
    adapter+=helper[helper.index("pub(super) fn status("):helper.index("pub(super) fn validate_inertia(")]
    body.write_text(s[:s.index("pub(crate) fn rigid_pose(")]+adapter+s[s.index("pub(crate) fn read<C:"):])

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def install_query_provider(work):
    core=work/"game/physics/core"
    assert core.is_symlink() and core.resolve()==(game/"physics/core").resolve()
    core.unlink()
    shutil.copytree(game/"physics/core",core,ignore=shutil.ignore_patterns("target"))
    path=core/"src/query/geometry.rs"
    text=path.read_text()
    adapter=Path("geometry/oracle/adapter/convex.rs").read_text()
    path.write_text(text[:text.index("    pub fn rounded(")]+adapter+
                    text[text.index("    pub fn planar("):text.index("    /// A closed convex")]+
                    text[text.index("    fn segment("):])

def suites():
    work=build/"integrated"
    if work.exists(): shutil.rmtree(work)
    copy_workspace(game,work)
    install_query_provider(work)
    install(work/"game/physics/3d/src")
    from frames import compare
    evidence["query_frames"]=compare()
    tests={}
    for pkg in ("3d","hulls"):
        for p in (work/"game/physics"/pkg/"tests").rglob("*"):
            if p.is_file():
                assert p.read_bytes()==(game.parent/p.relative_to(work)).read_bytes()
                tests[str(p.relative_to(work))]=digest(p)
    flags=f"-Ldependency={build} --extern group_bridge={build}/libgroup_bridge.rlib"
    env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,CARGO_PROFILE_DEV_DEBUG="0")
    results={}
    data=dict(evidence,results=results,tests=tests,source=digest(build/"geometry.lsrk"),
              bindings=digest(build/"abi/geometry.rs"),object=digest(build/"group.o"),
              adapter={str(p):digest(p) for group in ("geometry","bodies","broad","terrain","mesh","convex")
                       for p in sorted(Path(group,"oracle/adapter").glob("*.rs"))})
    for name,pkg,targets,args in [
        ("corpus","3d",["--lib"],["--include-ignored","geometry_corpus::matrix::","geometry_corpus::rest::","edge_tests::","through_tests::"]),
        ("queries","3d",["--test","queries"],["--include-ignored"]),
        ("hulls","hulls",[],["--include-ignored"]),
        ("3d","3d",[],[])]:
        cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-game-physics-"+pkg,*targets,"--","--test-threads=1",*args]
        log=build/(name+".log")
        with log.open("w") as out:
            proc=subprocess.run(cmd,env=env,cwd=work/"game",stdout=out,stderr=subprocess.STDOUT)
        results[name]=summarize(log.read_text(),[dict(command=cmd,exit=proc.returncode)])
        print(name,proc.returncode,results[name]["totals"],flush=True)
        (build/"integration.json").write_text(json.dumps(data,indent=2)+"\n")
    Path("geometry/integration.json").write_bytes((build/"integration.json").read_bytes())
    from control import control
    control()

if __name__=="__main__":
    native()
    suites()
