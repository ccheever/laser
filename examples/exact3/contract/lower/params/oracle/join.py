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
