"""Stage a private session graph. Keep checks' upstream byte assertions active."""
from pathlib import Path
import shutil


def project(parent):
    root=Path.cwd().parent
    dest=parent/"session"
    dest.mkdir()
    for f in root.iterdir():
        if f.name=="checks":
            shutil.copytree(f,dest/f.name)
        elif f.name not in ("joined.json","evidence.json","suite.json"):
            (dest/f.name).symlink_to(f)
    for f in root.parent.iterdir():
        if f!=root:
            (parent/f.name).symlink_to(f)
    member=Path("contract/syntax/members/test_steps.lsrk")
    local=dest/"checks/vendor"/member
    current=parent/member
    if local.read_bytes()!=current.read_bytes():
        print("Refreshing checks scratch dependency from",member,flush=True)
        shutil.copyfile(current,local)
    return dest
