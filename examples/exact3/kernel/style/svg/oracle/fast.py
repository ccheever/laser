"""Run one feature's fixed Rust vectors before the complete replay."""
import os, sys
from pathlib import Path
import run as svg
from focus import focus

names = {
    'origin_value': ([18], 'axis_tags'),
    'filter_text': ([19], 'filter_rows'),
    'paint_value': ([20,21,22,23], 'color_payload'),
    'geometry': ([24,25], 'geometry_storage radius_query'),
}
name = sys.argv[1]
kinds,probe = names[name]
text = svg.tests().split('@export_abi\nfn test_ks_svg_0()')[0]
raw = [bytes.fromhex(line.split()[1]) for line in (svg.here/'vectors.txt').read_text().splitlines()]
vectors = [v for v in raw if int.from_bytes(v[:4],'little') in kinds]
assert vectors
checks = ''
for i in range(0,len(vectors),12):
    batch = []
    for v in vectors[i:i+12]:
        import struct
        m,a,b,c,d=struct.unpack('<5I',v[:20])
        values=[v[20:20+a],v[20+a:20+a+b],v[20+a+b:20+a+b+c],v[20+a+b+c:]]
        s,t,r,w=['b"'+''.join('\\x%02x'%x for x in field)+'"' for field in values]
        if m==18: call=f'ks_svg_check_origin({w})'
        elif m==19: call=f"ks_svg_check_filter_text(s: {s},t: {t},w: {w})"
        elif m<=23: call=f"ks_svg_check_paint_value(m: {m},s: {s},w: {w})"
        elif m<=25: call=f"ks_svg_geometry_vector(m: {m},s: {s},w: {w})"
        else: raise ValueError(m)
        batch.append(f'\tif not {call}: return false')
    checks+=f'\nfn test_fast_{i}() -> bool:\n\tfacets fuel\n'+'\n'.join(batch)+'\n\treturn true\n'
body=svg.code()+text
code=focus(body+checks,checks,' '.join('test_ks_svg_'+p for p in probe.split()))
path=Path(os.environ['KMUTATE_ROOT'])/'fast.lsrk'
path.write_text(code)
os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
