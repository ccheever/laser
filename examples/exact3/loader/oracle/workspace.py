from pathlib import Path
import os, shutil
root = Path(os.environ["LANE_ROOT"])
r, w = root/"rust",root/"scratch"/"integrated"
w.mkdir(exist_ok=True)
for path in r.iterdir():
    if path.name=="loader":continue
    dest=w/path.name
    if not dest.exists():
        if path.is_file():shutil.copy(path,dest)
        else:dest.symlink_to(path)
if not (w/"loader").exists():shutil.copytree(r/"loader",w/"loader")
