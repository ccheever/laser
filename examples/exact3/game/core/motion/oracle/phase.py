from pathlib import Path
import os,subprocess
here=Path(os.environ['here'])
code=Path('sampling.lsrk').read_text()+(here/'oracle/phase.lsrk').read_text()
rows=Path('phase.bin').read_bytes()
assert len(rows)%44==0
for i in range(0,len(rows),44*4096):
    data=''.join(f'\\x{x:02x}' for x in rows[i:i+44*4096])
    code+=f'pub fn test_gc_retarget_{i//44}() -> bool:\n\treturn gc_motion_phase(b"{data}")\n'
count=0
for row in Path('ranges.txt').read_text().splitlines():
    ticks,curve,end,start,prior,step=row.split()
    count+=3*65536-1+(65536 if curve=='4' else 0)
    for i in range(0,65536,4096):
        code+=f'''pub fn test_gc_bits_{ticks}_{curve}_{i}() -> bool:
\treturn gc_motion_range(first: {i},limit: {i+4096},ticks: {ticks},curve: {curve},end: {end},start: {start},prior: {prior},step: {step})
'''
Path('phases.lsrk').write_text(code)
print(len(rows)//44,'phase calls and',count,'boundaries',flush=True)
subprocess.run([os.environ['LASER'],'test','phases.lsrk'],check=True)
