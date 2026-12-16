"""Stage a group with the exact published provider release it consumed."""
import hashlib,json,shutil
from pathlib import Path

pins=json.loads(Path(__file__).with_name('provider-pins.json').read_text())

def check(group,rel,copy,current):
    data=copy.read_bytes()
    if data==current.read_bytes(): return False
    digest=pins['groups'].get(group,{}).get(str(rel))
    if not digest or digest!=hashlib.sha256(data).hexdigest():
        raise ValueError(f'Unrecognized {group} provider {rel}')
    print('Published provider',group,rel,pins['revision'][:10],flush=True)
    return True

def project(root,work,name):
    # A group check may regenerate evidence. Keep each other writer's
    # checkout immutable. Mirror the path and expose sibling providers.
    clone=work/'clone'
    if clone.exists(): shutil.rmtree(clone)
    here=clone
    for origin,part in [(root.parents[2],'examples'),(root.parents[1],'exact3'),(root.parent,'apple'),(root,name)]:
        here.mkdir(exist_ok=True)
        for item in origin.iterdir():
            peer=here/item.name
            if item.name not in {part,'.git'} and not peer.exists() and not peer.is_symlink():
                peer.symlink_to(item,target_is_directory=item.is_dir())
        here=here/part
        if here.is_symlink(): here.unlink()
    if here.exists(): shutil.rmtree(here)
    shutil.copytree(root/name,here,symlinks=True)
    # Materialize only the paths that moved since the provider release.
    # Never write through one of the links back to the checkout.
    for filename in pins['groups'].get(name,{}):
        rel=Path(filename)
        copy=here/'vendor'/rel
        if check(name,rel,copy,root.parent/rel):
            dest=here.parent.parent
            for part in rel.parts[:-1]:
                dest=dest/part
                if dest.is_symlink():
                    source=dest.resolve()
                    dest.unlink()
                    dest.mkdir()
                    for path in source.iterdir():
                        (dest/path.name).symlink_to(path,target_is_directory=path.is_dir())
            path=dest/rel.name
            if not path.is_symlink():raise RuntimeError(f'expected a scratch link for {path}')
            path.unlink()
            shutil.copyfile(copy,path)
    return here
