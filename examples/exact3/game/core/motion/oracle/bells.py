import os,subprocess,sys
from pathlib import Path
here=Path(os.environ['here'])
code=''.join((here/p).read_text() for p in ['index.lsrk','deadlines.lsrk','oracle/bells.lsrk'])
for path in sorted(Path().glob('bell_*.bin')):
    name=path.stem
    _,seed,size,remove=name.split('_')
    if len(sys.argv)>1 and size not in sys.argv[1:]: continue
    n=int(size)
    data=''.join(f'\\x{x:02x}' for x in path.read_bytes())
    code+=f'''pub fn test_gc_{name}() -> u32:
\tvar s: FixedArray[u64, {16*(n+4 if seed!='2' else n*2+2)}]=fixed_new()
\tvar batch: FixedArray[u64, {16*(2*n+4)}]=fixed_new()
\tvar prior: FixedArray[u64, {16*(2*n+4) if seed=='2' else 1}]=fixed_new()
\treturn gc_motion_bells(data: b"{data}", fault: {[0,3,4,5][int(seed)]}, edit s: s.as_mut_slice(), edit batch: batch.as_mut_slice(), edit prior: prior.as_mut_slice())
'''
Path('bells.lsrk').write_text(code)
subprocess.run([os.environ['LASER'],'test','bells.lsrk'],check=True)
