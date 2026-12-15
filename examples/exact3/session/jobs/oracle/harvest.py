"""Add read access to private owners in a scratch copy. Keep every body intact."""
from pathlib import Path
import os
import shutil


def prepare(target):
    tree=target/"session_measure"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(Path(os.environ["RUST_TREE"]),tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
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
}
""")
    shutil.copyfile("oracle/reference.rs",root/"examples/ses_jobs.rs")
    return tree
