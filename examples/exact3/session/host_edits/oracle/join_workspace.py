"""Assemble with current upstream providers in a private session copy."""
from pathlib import Path
import hashlib
import shutil


def workspace(here,tmp):
    root=Path(tmp)/"session"
    shutil.copytree(here.parent,root,symlinks=True)
    for other in here.parent.parent.iterdir():
        if other.is_dir() and other!=here.parent:
            (Path(tmp)/other.name).symlink_to(other,target_is_directory=True)
    changes={}
    providers={"checks":["contract/syntax/members/test_steps.lsrk"],
               "editing":["forma/edit/"+f+".lsrk" for f in ("packet","roles","declarations")]}
    for group,name in [(g,f) for g,files in providers.items() for f in files]:
        source=here.parent.parent/name
        dst=root/group/"vendor"/name
        if source.read_bytes()!=dst.read_bytes():
            assert not dst.is_symlink() and root in dst.resolve().parents
            shutil.copyfile(source,dst)
            changes[name]=hashlib.sha256(source.read_bytes()).hexdigest()
            print("Temporary provider",group,name,changes[name],flush=True)
    return root,changes
