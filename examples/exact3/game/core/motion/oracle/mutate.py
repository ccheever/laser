"""A compiler rejection does not count as a killed mutant."""
import os
from pathlib import Path
import subprocess

edits = [
    ('high','tick_hi>start_hi or','false or'),
    ('equal','tick_hi==start_hi and tick_lo>=','tick_hi==start_hi and tick_lo>'),
    ('past','high==as_u32(1) and tick_lo>=','high==as_u32(1) and tick_lo>'),
    ('borrow','start_lo+tick_lo+as_u32(1)','start_lo+tick_lo+as_u32(0)'),
    ('easein','return t*t\n','return t\n'),
    ('easeout','return t*(f64_to_f32(2.0)-t)','return t'),
    ('smooth','f64_to_f32(3.0)-f64','f64_to_f32(3.5)-f64'),
    ('step','if t>=f64_to_f32(1.0):\n\t\t\t','if t>f64_to_f32(1.0):\n\t\t\t'),
    ('units','whole&as_u32(255)','whole&as_u32(127)'),
    ('carry','if whole>as_u32(4294967295)-(units>>as_u32(16)):\n\t\treturn f64_to_f32(1.0)','if whole>as_u32(4294967295)-(units>>as_u32(16)):\n\t\treturn f64_to_f32(0.0)'),
    ('prior','and part<start_phase','and part<=start_phase'),
    ('instant','if ticks==as_u32(0):\n\t\treturn f64_to_f32(1.0)','if ticks==as_u32(0):\n\t\treturn f64_to_f32(0.0)'),
    ('end','if elapsed>=ticks','if elapsed>ticks'),
    ('hold','or curve==as_u32(4)','or curve==as_u32(5)'),
    ('duration','gc_sampling_f32(x: ticks)*f64_to_f32(65536.0)','gc_sampling_f32(x: ticks)*f64_to_f32(131072.0)'),
    ('precision','t: full_t, c: full','t: full_t, c: false'),
    ('far','let far=low or','let far=false and'),
    ('number','return gc_sampling_exact_lerp(a: value','return gc_sampling_exact_lerp(a: goal'),
    ('colour','return gc_sampling_exact_colour(a: value','return gc_sampling_exact_colour(a: goal'),
    ('half','+as_u32(128))>>','+as_u32(127))>>'),
    ('weight','*f64_to_f32(256.0)+','*f64_to_f32(255.0)+'),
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
