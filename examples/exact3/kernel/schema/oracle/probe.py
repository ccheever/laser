"""kmutate command. Build the copied K and exercise all recorded predicates.
Use a single ABI library for the runtime, reader and schema audit. The normal
gate also tests each unmodified module separately on all three arms.
"""
import ctypes as c
import os
from pathlib import Path
import re
import subprocess
import sys

root=Path.cwd()
s=Path(os.environ['S'])
sys.path.insert(0,str(root/'build'))
import generate

subprocess.run([sys.executable,'join.py','--replay'],check=True)
path=s/'schema.lsrk'
with path.open('a') as output:
    for name in ('json','emit','digest','validate','lengths','scale_checks','audit'):
        print(Path('build',name+'.lsrk').read_text(),file=output)
    # Keep one definition of the ROM and the common records in this joined
    # probe. The separate import gate verifies their public visibility.
    for name in ('interface','borrowed','text_view','oracle/consumer'):
        part=Path(name+'.lsrk').read_text()
        print(re.sub(r'^from .*\n|^pub ', '', part, flags=re.M),file=output)
abi=s/'native'
subprocess.run([os.environ['LASER'],'build',path,'--target=native64','--dev','--lean','--emit-abi',abi],stdout=subprocess.DEVNULL,check=True)
subprocess.run(['clang','-ffp-contract=off','-std=c11','-O0','-fPIC','-shared',abi/'schema.c','-o',abi/'probe.so'],check=True)
lib=c.CDLL(str(abi/'probe.so'))
names=re.findall(r'uint32_t (laser_test_\w+)\(', (abi/'schema.h').read_text())
rows=Path('oracle/vectors.tsv').read_text().splitlines()
assert len([f for f in names if f.startswith('laser_test_sc_vector_')])==(len(rows)+7)//8
# Fail promptly on a broken scalar cursor before malformed UTF-8 probes.
assert generate.run(lib.laser_sc_utf8,generate.buf(b'abc'),ret=c.c_bool)
for name in names:
    passed=c.c_bool()
    status=getattr(lib,name)(c.byref(passed))
    if status or not passed.value: raise RuntimeError((name,status))
generate.generate(lib)
assert (s/'rom.lsrk').read_bytes()==Path('rom.lsrk').read_bytes()
print(len(names),'tests including',len(rows),'predicates')
