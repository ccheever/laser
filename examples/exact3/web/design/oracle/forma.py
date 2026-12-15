"""Use Forma's published K edit job and its own sibling-facing adapter."""
import importlib.util
import os, shutil
from stage import root
origin=root.parents[1]/'forma'

def assembly():
    folder=root/'vendor/forma'
    paths=[folder/'forma_types.lsrk',*sorted((folder/'core').glob('*.lsrk'))]
    paths.extend(folder/'edit'/name for name in (folder/'edit/JOIN.txt').read_text().splitlines())
    parts=[]
    for p in paths:
        rel=p.relative_to(folder)
        ref=origin/('types.lsrk' if p.name=='forma_types.lsrk' else rel)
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
            assert p.resolve().is_relative_to(folder.resolve()) if hasattr(p,'is_relative_to') else str(p.resolve()).startswith(str(folder.resolve())+'/')
            p.write_text(s)
    start=os.getcwd()
    try:
        os.chdir(origin)
        module.bypass(Writer,folder/'src',origin/'edit')
    finally:
        os.chdir(start)
