"""A compiler rejection does not count as a killed mutant."""
import os
from pathlib import Path
import subprocess

edits = [
    ('low_a','a<=-literal_1_0e38','a<-literal_1_0e38'),
    ('low_b','b<=-literal_1_0e38','b<-literal_1_0e38'),
    ('high_a','a>=literal_1_0e38','a>literal_1_0e38'),
    ('high_b','b>=literal_1_0e38','b>literal_1_0e38'),
    ('whole','gc_sampling_f32(x: whole)+phase','gc_sampling_f32(x: moved)+phase'),
    ('high','tick_hi>start_hi or','false or'),
    ('equal','tick_hi==start_hi and tick_lo>=','tick_hi==start_hi and tick_lo>'),
    ('past','high==as_u32(1) and tick_lo>=','high==as_u32(1) and tick_lo>'),
    ('borrow','start_lo+tick_lo+as_u32(1)','start_lo+tick_lo+as_u32(0)'),
    ('easein','return t*t\n','return t\n'),
    ('easeout','return t*(literal_2_0-t)','return t'),
    ('smooth','literal_3_0-literal','literal_2_0-literal'),
    ('step','if t>=literal_1_0:\n\t\t\t','if t>literal_1_0:\n\t\t\t'),
    ('units','whole&as_u32(255)','whole&as_u32(127)'),
    ('carry','if whole>as_u32(4294967295)-(units>>as_u32(16)):\n\t\treturn literal_1_0','if whole>as_u32(4294967295)-(units>>as_u32(16)):\n\t\treturn literal_0_0'),
    ('prior','and part<start_phase','and part<=start_phase'),
    ('instant','if ticks==as_u32(0):\n\t\treturn literal_1_0','if ticks==as_u32(0):\n\t\treturn literal_0_0'),
    ('end','if elapsed>=ticks','if elapsed>ticks'),
    ('hold','or curve==as_u32(4)','or curve==as_u32(5)'),
    ('duration','gc_sampling_f32(x: ticks)*literal_65536_0','gc_sampling_f32(x: ticks)*(literal_65536_0+literal_65536_0)'),
    ('precision','t: full_t, c: full','t: full_t, c: false'),
    ('far','let far=low or','let far=false and'),
    ('number','return gc_sampling_exact_lerp(a: value','return gc_sampling_exact_lerp(a: goal'),
    ('colour','return gc_sampling_exact_colour(a: value','return gc_sampling_exact_colour(a: goal'),
    ('half','+as_u32(128))>>','+as_u32(127))>>'),
    ('weight','*literal_256_0+','*(literal_256_0-literal_1_0)+'),
    ('alpha','a: a>>as_u32(24)','a: a>>as_u32(25)'),
]
source=Path('small.lsrk').read_text()
failed=[]
for name,old,new in edits:
    assert source.count(old)==1,old
    path=Path('mut_'+name+'.lsrk')
    path.write_text(source.replace(old,new))
    r=subprocess.run([os.environ['LASER'],'test',str(path)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    path.with_suffix('.log').write_text(r.stdout)
    if not r.returncode or 'FAIL test_gc_' not in r.stdout:
        print(name,r.stdout,flush=True)
        failed.append(name)
assert not failed,failed
print('rejected',len(edits),'mutations')
