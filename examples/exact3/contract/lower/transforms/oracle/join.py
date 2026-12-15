"""Join once, or print only this group's production files."""
from pathlib import Path
import runpy, sys, os
root = Path(__file__).resolve().parents[1]
lower = Path(os.environ.get("CL_LOWER",root.parent))
lead = runpy.run_path(lower/'oracle/join.py')

def body():
    return '\n'.join(lead['joined'](root / p) for p in (root/'sources.txt').read_text().split())

def stage(path):
    (path/'types.lsrk').write_bytes((lower/'types.lsrk').read_bytes())

def joined():
    deps=lead['library'](extra=(root/'base.txt').read_text().split(),syntax=True)
    tags='\n'.join(lead['joined'](lower/'tags'/p) for p in (lower/'tags/sources.txt').read_text().split())
    return lead['import_records'](deps+'\n'+tags+'\n'+body())

if __name__ == '__main__':
    print(body() if sys.argv[1:]==['--body'] else joined())
