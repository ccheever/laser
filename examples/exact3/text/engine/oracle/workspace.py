"""Stage unmodified Cargo packages in a lane-local, locked workspace."""
import os
from pathlib import Path
import shutil

root = Path(os.environ["LANE_ROOT"])
src = root / "rust"
here = Path(__file__).resolve().parent
scratch = root / "scratch"
members = ["layout/api", "layout/unit", "text/engine", "text/tables", "text/balance"]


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
