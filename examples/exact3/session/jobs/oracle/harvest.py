"""Add read access to private owners in a scratch copy. Keep every body intact."""
from pathlib import Path
import os
import shutil


def prepare(target,dest):
    tree=target/"session_measure"
    import subprocess
    source=Path(os.environ["RUST_TREE"]).resolve()
    assert tree.resolve().parent==target and source!=tree.resolve()
    if shutil.which("rsync"):
        subprocess.run(["rsync","-a","--delete","--exclude=.git","--exclude=target",str(source)+"/",str(tree)+"/"],check=True)
    else:
        if tree.exists():
            shutil.rmtree(tree)
        shutil.copytree(source,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    root=tree/"session"
    (root/"examples").mkdir(exist_ok=True)
    for module,probe in [("handles","handles"),("paint_requests","paint")]:
        with (root/f"src/{module}.rs").open("a") as out:
            out.write("\npub(crate) mod jobs_probe {\n"+Path(f"oracle/{probe}.rs").read_text()+"\n}\n")
    with (root/"src/lib.rs").open("a") as out:
        out.write("""
pub fn jobs_vectors(dir:&std::path::Path) {
    handles::jobs_probe::sample(dir);
    paint_requests::jobs_probe::sample(dir);
    handles::jobs_probe::walk(dir);
}
""")
    shutil.copyfile("oracle/reference.rs",root/"examples/ses_jobs.rs")
    shutil.copyfile("oracle/adapter/record.rs",root/"examples/record.rs")
    shutil.copyfile("oracle/gen_records.rs",root/"examples/gen_records.rs")
    shutil.copyfile("oracle/generated.rs",root/"examples/generated.rs")
    shutil.copyfile(dest/"jobs.rs",root/"examples/jobs_ffi.rs")
    return tree

def restore(tree):
    for name in ("handles","paint_requests","lib"):
        rel=Path("session/src",name+".rs")
        shutil.copyfile(Path(os.environ["RUST_TREE"])/rel,tree/rel)
    for name in ("ses_jobs","jobs_ffi","generated","gen_records","record"):
        (tree/"session/examples"/(name+".rs")).unlink()
