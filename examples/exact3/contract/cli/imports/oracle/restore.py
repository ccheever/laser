"""Reuse only a stock scratch copy that still matches the whole Rust archive."""
import filecmp
import os
from pathlib import Path
import shutil
import subprocess
import sys

root=Path.cwd()
tree=root/'tree'
src=Path(os.environ['RUST_TREE']).resolve()
lead=Path(__file__).resolve().parents[2]/'oracle/adapter/integrate.py'
bodies={'contract/cli/src/sources/'+name+'.rs' for name in
        ('entry_file','helpers','home','library','members','packages','refused','uses')}

def inventory(folder):
    found=set()
    for base, dirs, files in os.walk(folder,onerror=raise_error):
        if base==str(folder):
            dirs[:]=[d for d in dirs if d not in {'.git','target'}]
            if folder==tree:
                files.remove('.cli-scratch-copy')
        for name in dirs+files:
            at=Path(base)/name
            found.add(str(at.relative_to(folder)))
    return found

def raise_error(error):
    raise error

def restore():
    if tree.is_symlink() or not (tree/'.cli-scratch-copy').is_file(): return False
    if not (tree/'.git').is_dir() or (tree/'.git').is_symlink(): return False
    items=inventory(src)
    if inventory(tree)!=items: return False
    tracked=set()
    for rel in sorted(items):
        a,b=src/rel,tree/rel
        if a.lstat().st_mode!=b.lstat().st_mode: return False
        if a.is_symlink():
            if os.readlink(a)!=os.readlink(b): return False
        elif a.is_dir(): continue
        elif not a.is_file(): return False
        elif rel in bodies:
            if b.stat().st_nlink!=1: return False
            shutil.copy2(a,b)
        elif not filecmp.cmp(a,b,shallow=False): return False
        tracked.add(os.fsencode(rel))
    names=subprocess.check_output(['git','ls-files','-z'],cwd=tree).split(b'\0')
    if set(names[:-1])!=tracked: return False
    subprocess.run(['git','update-index','--refresh'],cwd=tree,check=True)
    return subprocess.run(['git','diff-files','--quiet'],cwd=tree).returncode==0

if __name__=='__main__':
    try:
        ok=restore()
    except (OSError,ValueError,subprocess.CalledProcessError):
        ok=False
    if not ok:
        print('Recreate clean archive and index')
        subprocess.run([sys.executable,lead,'stock'],check=True)
    else:
        print('Verified complete archive and index')
        for module in ('excerpt.rs','diff.rs','root.rs','workspace_policy.rs','resolve.rs','lib.rs','faces.rs','agent_manifest.rs','grants.rs','grants/literals.rs'):
            (tree/'contract/cli/src'/module).touch()
