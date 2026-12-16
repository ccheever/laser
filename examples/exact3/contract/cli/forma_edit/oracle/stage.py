from pathlib import Path
import os, shutil, subprocess

rust = Path(os.environ.get('RUST_TREE',os.devnull)).resolve()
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
    for path in ('contract/cli/Cargo.toml','Cargo.lock'):
        original=(rust/path).read_bytes()
        if (tree/path).read_bytes()!=original:(tree/path).write_bytes(original)
    for generated in (src/'fe.rs',src/'fe_packet.rs',src/'fe_design.rs',src/'fe_versions.rs',src.parent/'build.rs'):
        assert not (rust/'contract/cli'/generated.relative_to(src.parent)).exists()
        generated.unlink(missing_ok=True)
    for name in (*modules, 'main','lib','retained','session','cx','forma_params'):
        path = src/(name+'.rs')
        orig = (rust/'contract/cli/src'/path.name).read_bytes()
        if path.read_bytes()!=orig: path.write_bytes(orig)
if __name__=='__main__': stage()

def compatible_sdks():
    # Keep an explicit caller choice. The command-line tools can include
    # an older SDK even when the active Xcode only ships a newer one.
    if os.environ.get('SDKROOT') or not shutil.which('xcode-select'): return []
    dev=Path(subprocess.check_output(['xcode-select','-p'],text=True).strip())
    clt=Path(dev.anchor)/'Library/Developer/CommandLineTools'
    return sorted((clt/'SDKs').glob('MacOSX26*.sdk'))
