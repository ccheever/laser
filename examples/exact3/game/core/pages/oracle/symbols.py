"""Check the actual exported symbols, including objects not pulled in on macOS."""
import subprocess

def exports(file):
    out=subprocess.check_output(['nm','-g',file],text=True)
    symbols={cols[-1].lstrip('_') for line in out.splitlines()
             if len(cols:=line.split())>=3 and cols[-2]=='T'}
    assert symbols,file
    return symbols

pages=exports('libpages.a')
projection=exports('libprojection.a')
assert not pages & projection,sorted(pages & projection)
assert any(s.startswith('gc_projection_') for s in projection)
print('disjoint exports',len(pages),len(projection))
