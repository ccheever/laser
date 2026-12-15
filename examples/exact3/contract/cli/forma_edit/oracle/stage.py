from pathlib import Path
import os, shutil, subprocess

rust = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'cli-forma-edit'
tree = work / 'tree'
src = tree / 'contract/cli/src'
here = Path(__file__).resolve().parent
modules = ('forma_contract','forma_rows','forma_param_lines','forma_ops','forma_history')
def stage():
    work.mkdir(parents=True,exist_ok=True)
    if not (tree / '.git').is_dir():
        shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,n: ['target','.git'] if Path(p)==rust else [])
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
        subprocess.run(['git','add','-f','.'],cwd=tree,check=True)
    for generated in (src/'fe.rs',src/'fe_packet.rs',src.parent/'build.rs'):
        assert not (rust/'contract/cli'/generated.relative_to(src.parent)).exists()
        generated.unlink(missing_ok=True)
    for name in (*modules, 'main'):
        path = src/(name+'.rs')
        orig = (rust/'contract/cli/src'/path.name).read_bytes()
        if path.read_bytes()!=orig: path.write_bytes(orig)
if __name__=='__main__': stage()
