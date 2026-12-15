"""Trim unrelated workspace members (including the git-only JS toolchain).
All fixtures, sources, dependency versions and profiles come from the pin.
"""
from pathlib import Path
import os, shutil, subprocess, re
root = Path(os.environ["RUST_TREE"]).resolve()
work = Path("work")
work.mkdir()
for child in root.iterdir():
    if child.name not in {"contract", "Cargo.toml", "Cargo.lock", ".git", "target", ".cargo"}:
        (work/child.name).symlink_to(child)
(work/"contract").mkdir()
for child in (root/"contract").iterdir():
    dst = work/"contract"/child.name
    if child.name=="syntax":
        shutil.copytree(child,dst)
    else:
        dst.symlink_to(child)
config = re.sub(r"(?ms)^\[workspace.dependencies\].*?(?=^\[profile.release\])", "", (root/"Cargo.toml").read_text())
(work/"Cargo.toml").write_text('[workspace]\nmembers = ["contract/syntax","contract/validate"]\nresolver = "2"\n' + config[config.index('[workspace.package]'):])
shutil.copyfile(root/"Cargo.lock",work/"Cargo.lock")
subprocess.run(["cargo","metadata","--offline","--format-version","1"],cwd=work,check=True,stdout=subprocess.DEVNULL)
def packages(folder):
    return set(re.findall(r'\[\[package\]\]\nname = .*\nversion = .*\n(?:source = .*\nchecksum = .*\n)?',(folder/"Cargo.lock").read_text()))
assert packages(work)<=packages(root)
