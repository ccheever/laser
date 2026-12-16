"""Reproduce the narrow geometry test inputs alongside the live integrated build."""
import hashlib,json,os,shutil
from pathlib import Path

root=Path.cwd()
assert (root/"geometry/check.sh").is_file()
dst=Path(os.environ["P3_BUILD"]).resolve()/"narrow"
dst.mkdir(exist_ok=True)
# Replay the independent four-group checks on the same set of exports.
# No caller in this closure uses the new mesh admission / topology exports.
for name in ("geometry","rotation","convex","vendor","types.lsrk","shared"):
    target=dst/name
    if not target.is_symlink(): target.symlink_to(root/name)
    assert target.resolve()==(root/name).resolve()
for name in ("mesh","oracle"):
    folder=dst/name
    if folder.exists(): shutil.rmtree(folder)
    shutil.copytree(root/name,folder,ignore=shutil.ignore_patterns("__pycache__"))
manifest=dst/"mesh/join"
manifest.write_text(manifest.read_text().removesuffix("access.lsrk\n"))
# Only the broad join list changed in the lead's builder. Reconstruct
# that exact script for the original sweeps and verify its saved digest.
join=dst/"oracle/join.py"
added=',Path("shared/overlaps.lsrk"),Path("shared/links.lsrk"),Path("shared/worklists.lsrk")'
join.write_text(join.read_text().replace(added,""))
pinned=json.loads((root/"geometry/sweep.json").read_bytes())
assert hashlib.sha256(join.read_bytes()).hexdigest()==pinned["scripts"]["oracle/join.py"]
