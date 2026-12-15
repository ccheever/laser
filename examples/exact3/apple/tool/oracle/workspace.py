"""Build only in a private workspace. Never edit the supplied Rust tree."""
import os
import shutil
import subprocess
from pathlib import Path

root = Path(os.environ["RUST_TREE"]).resolve()
work = Path(os.environ["AT_WORK"]).resolve()
copy = work / "exact3"
if root == copy or root.is_relative_to(copy):
    raise ValueError("scratch must be separate from the reference")
if copy.exists():
    if not (work / ".controls-workspace").exists():
        raise ValueError("use a dedicated empty AT_WORK for the disposable checkout")
    shutil.rmtree(copy)
(work / ".controls-workspace").touch()
def ignore(directory, names):
    if Path(directory) == root:
        return {".git", "target"} | {p for p in names if work.is_relative_to(root / p)}
    return set()
shutil.copytree(root, copy, symlinks=True, ignore=ignore)
# The archive has no .git directory. Resident tests enumerate the checkout
# with git ls-files --cached --others --exclude-standard.
subprocess.run(["git", "init", "-q"], cwd=copy, check=True)
examples = copy / "apple/tool/examples"
examples.mkdir(exist_ok=True)
shutil.copyfile("oracle/reference.rs", examples / "at_reference.rs")
# The receiver uses the same typed bytecode columns as core-plan.
shutil.copyfile("vendor/engine/core_plan/bytecode/oracle/adapter/tables.rs", examples / "at_core_tables.in")
shutil.copyfile("oracle/app_inputs.rs", examples / "at_app_inputs.in")
