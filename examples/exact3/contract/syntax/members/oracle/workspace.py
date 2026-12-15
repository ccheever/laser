"""Keep the original release and dev profiles, source, tests and repository fixtures."""
import os
from pathlib import Path
import shutil

base = Path(os.environ["RUST_TREE"]).resolve()
local = Path(__file__).parent
work = Path("work")
work.mkdir()
# Keep the fixture walk intact and write only to the copied syntax package.
for entry in base.iterdir():
    if entry.name not in (".git", "target", "contract", "Cargo.toml", "Cargo.lock"):
        (work/entry.name).symlink_to(entry)
(work/"contract").mkdir()
for entry in (base/"contract").iterdir():
    target = work/"contract"/entry.name
    if entry.name == "syntax":
        shutil.copytree(entry, target)
    else:
        target.symlink_to(entry)

manifest = (base/"Cargo.toml").read_text()
package = manifest[manifest.index("[workspace.package]"):manifest.index("[workspace.dependencies]")]
profiles = manifest[manifest.index("[profile.release]"):]
(work/"Cargo.toml").write_text('[workspace]\nmembers=["contract/syntax","contract/validate"]\n'
                               'resolver="2"\n'+package+profiles)

# No network resolution. Check the pre-pruned lock against the reference.
def pins(lock):
    for entry in lock.read_text().split("[[package]]")[1:]:
        yield entry.split("dependencies =")[0].strip()
assert set(pins(local/"Cargo.lock")) <= set(pins(base/"Cargo.lock"))
shutil.copy(local/"Cargo.lock",work/"Cargo.lock")
