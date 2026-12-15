"""Small locked Cargo workspace for the two suites and their build dependencies."""
from pathlib import Path
import re
import shutil

MEMBERS = ("layout/api", "layout/unit", "layout/block", "layout/flex", "text/engine", "text/tables")


def identity(lock):
    # Cargo uses one string field per line for names, versions, sources and checksums.
    return {tuple(re.findall(r'^(name|version|source|checksum) = "([^"]+)"', package, re.M))
            for package in lock.split("[[package]]")[1:]}


def checkout(tree, dest):
    if dest.exists():
        shutil.rmtree(dest)
    dest.mkdir(parents=True)
    for member in MEMBERS:
        shutil.copytree(tree / member, dest / member)
    tool = Path("tools/browser/cargo.rs")
    (dest / tool.parent).mkdir(parents=True)
    shutil.copyfile(tree / tool, dest / tool)
    # Keep workspace profiles, including ThinLTO for the paid-by-use examples.
    manifest = (tree / "Cargo.toml").read_text()
    members = "members = [" + ", ".join(f'"{p}"' for p in MEMBERS) + "]"
    manifest, changed = re.subn(r"(?ms)^members\s*=\s*\[.*?\]", members, manifest, count=1)
    assert changed
    (dest / "Cargo.toml").write_text(manifest)
    # Block is only a library dependency. Its own test graph is unrelated.
    block = dest / "layout/block/Cargo.toml"
    block.write_text(block.read_text().split("[dev-dependencies]")[0])
    lock = Path(__file__).with_name("scene.lock").read_text()
    assert identity(lock) <= identity((tree / "Cargo.lock").read_text()), "reference lock changed"
    (dest / "Cargo.lock").write_text(lock)
    return dest
