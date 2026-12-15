from pathlib import Path
import os, runpy, sys

root = Path(__file__).resolve().parents[1]
parts = (root/'sources.txt').read_text().splitlines()
vendored = (root/'vendor.txt').read_text().splitlines()
services = ['design','occurrences','expansion','classes']
def body(standalone=False):
    files = vendored+parts if standalone else parts
    return '\n'.join((root / p).read_text().expandtabs(2) for p in files)

def library(parent=None):
    """Use the lead's production join, including its shared service definitions once."""
    parent = parent or root.parent
    lead = runpy.run_path(str(parent/'oracle/join.py'))
    files = [parent/'vendor/forma/types.lsrk']
    files.extend(parent/'shared'/(name+'.lsrk') for name in services)
    files.extend(root/name for name in vendored+parts)
    return lead['library'](extra=['table'])+'\n'+'\n'.join(lead['joined'](p).expandtabs(2) for p in files)

if __name__=='__main__':
    print(body() if sys.argv[1:] == ['--body'] else library())

def check_snapshots():
    """Require the published snapshot used by the shared foundation."""
    snapshots = root.parents[2]/'base/snapshot'
    latest = max(p for p in snapshots.iterdir() if p.name.isdigit())
    result = {}
    for file in sorted((root.parent/'vendor/base').glob('*.lsrk')):
        if file.read_bytes() != (latest/file.name).read_bytes():
            raise RuntimeError(f'{file.name} differs from base snapshot {latest.name}')
        result[file.name] = latest.name
        print('base', file.name, latest.name, flush=True)
    for name in vendored:
        file = root/name
        if file.read_bytes() != (root.parents[2]/'num'/file.name).read_bytes():
            raise RuntimeError(f'{name} differs from shared num')
    return result
