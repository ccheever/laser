"""Append this group after the lead's foundation build."""
from pathlib import Path
import sys
import runpy

root = Path(__file__).resolve().parents[1]
parts = (root/'sources.txt').read_text().splitlines()

vendored = (root/'vendor.txt').read_text().splitlines()

def body(standalone=False):
    files = vendored+parts if standalone else parts
    return '\n'.join((root / p).read_text().expandtabs(2) for p in files)

def library():
    lead = runpy.run_path(str(root.parent/'oracle/join.py'))
    return lead['library']() + '\n' + body(standalone=True)

if __name__ == '__main__':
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
