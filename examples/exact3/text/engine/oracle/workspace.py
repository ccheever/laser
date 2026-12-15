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
    # The supplemental test changes lib.rs after the main suite. copy2
    # preserves old timestamps. Force Cargo to see the original on reruns.
    (dest / "text/engine/src/lib.rs").touch()
    cargo = (src / "Cargo.toml").read_text()
    workspace = '[workspace]\nresolver = "2"\nmembers = ' + str(members) + '\n'
    for heading in ("[workspace.package]", "[profile.release]"):
        workspace += heading + cargo.split(heading)[1].split("\n\n")[0] + "\n"
    (dest / "Cargo.toml").write_text(workspace)
    shutil.copyfile(here / "Cargo.lock", dest / "Cargo.lock")
    return dest


if __name__ == "__main__":
    prepare("stock")


def dependency_paths(run, workspace, env=None):
    # Cargo can put a crate in deps/ or in build/<package>/<hash>/out.
    # Use only artifacts that belong to this exact build.
    import json
    log = run("cargo", "build", "--release", "--offline", "--locked",
              "-p", "exact-text", "-p", "exact-layout", "-p", "exact-text-tables",
              "--message-format=json", cwd=workspace, env=env)
    dirs = set()
    for line in log.splitlines():
        if not line.startswith("{"):
            continue
        info = json.loads(line)
        if info.get("reason") == "compiler-artifact":
            dirs.update(Path(path).parent for path in info["filenames"]
                        if path.endswith((".rmeta", ".rlib")))
    assert dirs
    return [arg for d in sorted(dirs) for arg in ("-L", f"dependency={d}")]
