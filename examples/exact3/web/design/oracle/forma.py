"""Use Forma's published K edit job and its own sibling-facing adapter."""
import importlib.util
import os, shutil
from stage import root
origin=root.parents[1]/'forma'

def assembly():
    folder=root/'vendor/forma'
    paths=[folder/'forma_types.lsrk.src',*sorted((folder/'core').glob('*.lsrk.src'))]
    # The standalone mutation receipts also fingerprint the archived
    # vendor tree. Keep that snapshot intact. Only the extended Cargo
    # link consumes this newer Forma edit revision.
    update=root/'oracle/forma-edit'
    assert (update/'JOIN.txt').read_bytes()==(origin/'edit/JOIN.txt').read_bytes()
    paths.extend(folder/'edit'/(name+'.src') for name in (update/'JOIN.txt').read_text().splitlines())
    parts=[]
    for p in paths:
        rel=p.relative_to(folder).with_suffix('')
        ref=origin/('types.lsrk' if rel.name=='forma_types.lsrk' else rel)
        if rel.parent.name=='edit' and (update/p.name).exists(): p=update/p.name
        assert p.read_bytes()==ref.read_bytes(),rel
        parts.extend(line.expandtabs(2) for line in p.read_text().splitlines() if not line.startswith('from '))
    return '\n'.join(parts)+'\n'

def adapt(tree,dest):
    folder=dest/'forma'
    if folder.is_symlink(): folder.unlink()
    shutil.copytree(tree/'forma',folder,dirs_exist_ok=True,symlinks=True)
    assert not (folder/'src').is_symlink()
    spec=importlib.util.spec_from_file_location('edit_prepare',origin/'edit/oracle/prepare.py')
    module=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    class Writer:
        @staticmethod
        def write(p,s):
            p.resolve().relative_to(folder.resolve())
            p.write_text(s)
    start=os.getcwd()
    try:
        os.chdir(origin)
        module.bypass(Writer,folder/'src',origin/'edit')
    finally:
        os.chdir(start)
