"""Run full reachable definitions on the operations affected by one file."""
from pathlib import Path
import os,re,sys,zlib,subprocess
file=Path(os.environ['VIEW_FILE']).stem
work=Path(os.environ['VIEW_WORK'])
ops=dict(anatomy=[1],theme=[2],color_profile=[3],decorations=[4,5],keyframes=[6],
         parts=[7,8],states=[8],blocks=[7,8],imports=[9,10,11],members=[12,13,14,15,28],
         view=list(range(16,22)),regions=[22,23,24],function=[25],
         assertions=[26,27],style=[28,29],api=[30])
targets=ops.get(file,range(1,31))
pieces=[(work/'prefix.lsrk').read_text()]
for name in Path('sources.txt').read_text().split():
    code=Path(name).read_text()
    if name=='entry.lsrk' and file in ops:
        code=''.join(line for line in code.splitlines(keepends=True)
                     if not (m:=re.search(r'if op==(\d+): return cs_p_',line)) or int(m[1]) in targets)
    pieces.append(code)
if file=='extent':
    pieces.extend([Path('tests.lsrk').read_text(),(work/'replay.lsrk').read_text()])
else:
    pieces.append(Path('oracle/requests.lsrk').read_text())
    from trace import frames,emit
    Path('calls.bin').write_bytes(zlib.decompress(Path('oracle/calls.zlib').read_bytes()))
    # Every recorded request of the affected operations. One example per
    # progress transition let faults through whose inputs differed only in
    # rows, offsets or a second pending error (see AUDIT-RESPONSE.md).
    emit(frames([]))
    frames=Path('frames.lsrk').read_text()
    for m in re.finditer(r'^pub fn test_cs_view_op(\d+)_.*\n.*\n',frames,re.M):
        if int(m[1]) in targets:pieces.append(m[0])
    from trace import emit_short
    Path('refusals.bin').write_bytes(zlib.decompress(Path('oracle/refusals.zlib').read_bytes()))
    emit_short()
    for m in re.finditer(r'^pub fn test_cs_view_op(\d+)_short_.*\n.*\n',Path('short.lsrk').read_text(),re.M):
        if int(m[1]) in targets:pieces.append(m[0])
    # Check exact capacity and one short on this same copied implementation.
    from limits import emit_limits
    emit_limits()
    for part in re.split(r"(?=^pub fn test_cs_view_op)",Path("tight.lsrk").read_text(),flags=re.M):
        m=re.match(r"pub fn test_cs_view_op(\d+)_",part)
        if m and int(m[1]) in targets:pieces.append(part)
    # Helpers always; tests for every file outside the operation map, and
    # for a mapped file the tests whose names carry one of its operations.
    guards=Path("oracle/guards.lsrk").read_text()
    for part in re.split(r"(?=^pub fn test_cs_view_)",guards,flags=re.M):
        if file not in ops or not part.startswith("pub fn") or re.match(r"pub fn test_cs_view_op(\d+)_",part) and int(re.match(r"pub fn test_cs_view_op(\d+)_",part)[1]) in targets:pieces.append(part)
Path('inputs.lsrk').write_text('\n'.join(pieces))
with open('trial.lsrk','w') as stream:
    subprocess.run([sys.executable,'oracle/focus.py','inputs.lsrk'],stdout=stream,check=True)
result=subprocess.run([os.environ['LASER'],'test','trial.lsrk'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
out=result.stdout.decode(errors='replace')
print(out[:1200])
status='baseline' if Path(os.environ['VIEW_FILE']).read_bytes()==(work/os.environ['VIEW_FILE']).read_bytes() else 'changed'
(work/f'{file}.{status}.log').write_text(out)
sys.exit(result.returncode)
