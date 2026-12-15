"""Join committed declarations once. Append the body after dependencies."""
import sys, runpy
from pathlib import Path
src = Path(__file__).resolve().parents[1]
parts = [Path(p).stem for p in (src/'sources.txt').read_text().splitlines() if not p.startswith('vendor/')]
vendor = ['base/number','base/table','types/shared','types/url','base/pull','base/json','plan/types','plan/sources']
def read(p):
    return ''.join(line for line in (src/(p+'.lsrk')).read_text().splitlines(True)
                   if not line.startswith('from ')).expandtabs(2)+'\n'
def body():
    return ''.join(map(read,parts))
def prefix():
    lead=runpy.run_path(str(src.parent/'oracle/join.py'))['library']()
    return lead+'\n'+''.join(read('vendor/'+v) for v in vendor)
def library():
    return prefix()+body()
if __name__ == '__main__':
    print(body() if '--body' in sys.argv else library())
