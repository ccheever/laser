from pathlib import Path
import os
import shutil
import subprocess


def prepare(tree, build):
    work=build/"tree"
    if work.exists():
        shutil.rmtree(work)
    shutil.copytree(tree,work,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    return work


def harvest(work, build):
    src=work/"session/src/hosts.rs"
    before=src.read_bytes()
    try:
        linked=(work/"session/ses_bindings").is_dir()
        fixture=Path("oracle/harvest.rs").read_bytes()
        if linked:
            fixture=fixture.replace(b"held.first_secure_type",b"held.k_points.points.last().unwrap().first_secure.checked_sub(1)")
        src.write_bytes(before+b'\n#[cfg(test)] mod hosting_vectors {\n'+fixture+b'\n}\n')
        prefix="linked_" if linked else ""
        dest=build/(prefix+"journal.tsv")
        cmd=["cargo","test","--offline","--locked","-p","exact-session","--lib","hosts::hosting_vectors"]
        p=subprocess.run(cmd,cwd=work,env={**os.environ,"HOST_VECTORS":str(dest)},text=True,capture_output=True)
        (build/(prefix+"harvest.log")).write_text(p.stdout+p.stderr)
        if p.returncode or "2 passed" not in p.stdout:
            raise RuntimeError((p.stdout+p.stderr)[-3500:])
        return dest.read_text()
    finally:
        src.write_bytes(before)


if __name__=="__main__":
    build=Path(os.environ["CARGO_TARGET_DIR"])/"hosting"
    work=prepare(Path(os.environ["RUST_TREE"]),build)
    print(len(harvest(work,build).splitlines()))
