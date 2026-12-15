"""Join once, after the lead's declarations. --body emits only this group."""
import sys
from pathlib import Path
src = Path(__file__).resolve().parents[1]
lower = Path(__import__('os').environ.get('CL_LOWER',src.parent))
parts = (src/'sources.txt').read_text().splitlines()
def read(p):
    return ''.join(line for line in p.read_text().expandtabs(2).splitlines(True)
                   if not line.startswith('from '))
def library(body=False):
    own = '\n'.join(read(src/name) for name in parts)
    if body: return own
    import runpy
    return (runpy.run_path(str(lower/'oracle/join.py'))['library'](extra=['number'])+'\n'
            +own)
if __name__=='__main__':
    print(library('--body' in sys.argv))
