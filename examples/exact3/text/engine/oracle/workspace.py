"""Stage unmodified Cargo packages in a lane-local, locked workspace."""
import os
from pathlib import Path
import shutil

src = Path(os.environ["RUST_TREE"])
here = Path(__file__).resolve().parent
scratch = Path(os.environ["TMPDIR"])
members = ["layout/api", "layout/unit", "text/engine", "text/tables", "text/balance", "text/typeset"]


def prepare(name):
    dest = scratch / name
    for member in members:
        shutil.copytree(src / member, dest / member, dirs_exist_ok=True)
    cargo = (src / "Cargo.toml").read_text()
    workspace = '[workspace]\nresolver = "2"\nmembers = ' + str(members) + '\n'
    for heading in ("[workspace.package]", "[profile.release]"):
        workspace += heading + cargo.split(heading)[1].split("\n\n")[0] + "\n"
    (dest / "Cargo.toml").write_text(workspace)
    shutil.copyfile(here / "Cargo.lock", dest / "Cargo.lock")
    return dest


if __name__ == "__main__":
    prepare("stock")
