"""Materialize the two sibling K modules and optional native shim."""
from pathlib import Path
import shutil, sys
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root/'oracle'))
from source import files

def publish(dest):
    dest.mkdir(parents=True,exist_ok=True)
    parts=[name for name in files if name!='oracle/replay']
    parts.extend(['fields','paged/program','paged/runtime'])
    code='\n'.join((root/(name+'.lsrk')).read_text() for name in parts)
    # Keep the vendored base helpers private to avoid duplicate ABI symbols.
    code=code.replace('@export_abi\npub fn base_', 'fn base_')
    code=code.replace('@export_abi\n','').replace('fn md_valid(', 'pub fn md_valid(')
    (dest/'markdown_core.lsrk').write_text(code)
    for name in ('markdown.lsrk','markdown_bridge.h'):
        shutil.copyfile(root/'shared'/name,dest/name)

if __name__=='__main__':
    publish(Path(sys.argv[1]))
