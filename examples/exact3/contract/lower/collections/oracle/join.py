"""Generate one unit for record calls and Wasm, without any Rust input."""
import os
from pathlib import Path
import runpy

src = Path(__file__).resolve().parents[1]
lower = Path(os.environ.get("CL_LOWER", src.parent)).resolve()
foundation = runpy.run_path(str(lower/'oracle/join.py'))
order = [Path(p).stem for p in (src/'sources.txt').read_text().splitlines()]

def body():
    return '\n'.join((src/(p+'.lsrk')).read_text() for p in order)

def library():
    from frontend import services
    return foundation['library'](extra=['number']) + '\n' + (lower/'locales/intersect.lsrk').read_text() + '\n' + body() + '\n' + services(lower)

if __name__ == '__main__':
    print(body() if '--body' in __import__('sys').argv else library())
