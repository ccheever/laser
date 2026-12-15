"""Observe unmodified TriMesh3D::seal alongside a scratch copy with field access."""
from pathlib import Path
import shutil

def harvest(build,crate,rust,run):
    work=build/"mesh_sample"
    if work.exists():
        shutil.rmtree(work)
    src=work/"3d/src"
    shutil.copytree(crate/"src",src)
    for provider in ("core","sources","hulls"):
        (work/provider).symlink_to(crate.parent/provider,target_is_directory=True)
    oracle=Path("mesh/oracle")
    target=src/"geometry/mesh.rs"
    with target.open("a") as stream:
        stream.write("\n"+(oracle/"dump.rs").read_text())
    assert target.read_bytes().startswith((crate/"src/geometry/mesh.rs").read_bytes())
    run("env","CARGO_PKG_NAME=exact-game-physics-3d",*rust(True),"--crate-name=mesh_sample",
        "--crate-type=rlib",src/"lib.rs","-o","libmesh_sample.rlib")
    shutil.copyfile(crate/"tests/unit/mesh_tables.hex",build/"mesh_tables.hex")
    shutil.copyfile(oracle/"tables.rs",build/"tables.rs")
    run(*rust(),"--extern","mesh_sample=libmesh_sample.rlib","tables.rs","-o","tables")
    rows=run("./tables").splitlines(keepends=True)
    return ("".join(r for r in rows if not r.startswith("feature ")),
            "".join(r for r in rows if r.startswith("feature ")))


def codec_vectors(build,rust,run):
    shutil.copyfile("mesh/oracle/tables.txt",build/"tables.txt")
    shutil.copyfile("mesh/oracle/codec.rs",build/"codec.rs")
    cmd=rust()
    deps=rust(True)
    data=next(dep for dep in deps if str(dep).startswith("exact_game_data="))
    run(*cmd,"--extern",data,"codec.rs","-o","codec")
    return run("./codec")
