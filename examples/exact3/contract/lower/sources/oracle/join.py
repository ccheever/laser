"""Join only committed K, with foundation and its dependencies once."""
import sys
from pathlib import Path
src = Path(__file__).resolve().parents[1]
parts = ['fetches']
def body():
    return '\n'.join((src/(p+'.lsrk')).read_text() for p in parts)
def library():
    import runpy
    return runpy.run_path(str(src.parent/'oracle/join.py'))['library']()+'\n'+body()
if __name__ == '__main__':
    print(body() if '--body' in sys.argv else library())
