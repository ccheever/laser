"""Run inside kmutate's copy. Compile its own sources and compare the ABI."""
import ctypes as c
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
from replay import Slice
from join import join

prefix = sys.argv[1]
src = join()
private = Path('oracle/private.lsrk')
if private.exists():
    src += "\n"+private.read_text().expandtabs(2)
Path('audit.lsrk').write_text(src)
subprocess.run([os.environ['LASER'], 'build', 'audit.lsrk', '--dev', '--lean',
                '--force-all-checks', '--target=native64', '--emit-abi', '.'],
               check=True, stdout=subprocess.DEVNULL)
subprocess.run(['clang','-O0','-ffp-contract=off','-shared','-fPIC','audit.c','-o','audit.so'], check=True)
lib = c.CDLL('./audit.so')
run = getattr(lib, 'laser_'+prefix+'_run')
buffers = [c.create_string_buffer(4*262144) for _ in range(2 if prefix=='vl' else 6)]
args = [Slice(c.addressof(b),262144) for b in buffers]
# A changed loop guard can prevent a return even in a tiny test.
signal.alarm(60)
for name in re.findall(r'^pub fn (test_\w+)\(\) -> bool:', src, re.M):
    answer = c.c_bool()
    assert getattr(lib,'laser_'+name)(c.byref(answer))==0 and answer.value, name
# Each vector's smallest answering size of each loan (see replay.py).
loans = [0,1,2,3,5] if prefix=='cc' else [0,1]
pinned = [list(map(int,r.split())) for r in Path('oracle/workspace.txt').read_text().splitlines()]
minima = [r[0] for r in pinned]
for idx,row in enumerate(Path('oracle/vectors.txt').read_text().splitlines()):
    data,want = map(bytes.fromhex,row.split(' '))
    b = c.create_string_buffer(data)
    original = int.from_bytes(data[:4],'little')
    # The reference answers at minima[idx] words; so must the mutant.
    for cap in [262144,minima[idx],79,original-1,original,original+1,original+40,original+256,
                original+512,original+800,original+1200,original+2000]:
        args[0].n = cap
        if prefix=='cc':
            c.memset(c.addressof(buffers[-2]),0,8)
        n = c.c_uint()
        status = run(Slice(c.addressof(b),len(data)),*args,c.byref(n))
        assert not status, (idx,cap,status)
        if cap not in (262144,minima[idx]) and n.value==0xffffffff:
            if prefix=='cc':
                assert buffers[-2][:4]==bytes(4)
        else:
            assert n.value==len(want) and buffers[-1][:n.value]==want, (idx,cap,n.value)
    args[0].n = 262144
    # The other loans: the answer at each pinned minimum, and the answer or
    # a clean refusal (no trap) one below it, at half of it and at zero, so
    # a buffer that runs out early in a long write must still refuse.
    for k,least in zip(loans[1:],pinned[idx][1:]):
        for cap,must in [(least,True),(least-1,False),(least//2,False),(0,False)]:
            if cap<0: continue
            args[k].n = cap
            if prefix=='cc':
                c.memset(c.addressof(buffers[-2]),0,8)
            n = c.c_uint()
            status = run(Slice(c.addressof(b),len(data)),*args,c.byref(n))
            args[k].n = 262144
            assert not status, (idx,k,cap,status)
            if must or n.value!=0xffffffff:
                assert n.value==len(want) and buffers[-1][:n.value]==want, (idx,k,cap,n.value)
signal.alarm(0)
# Then the check's generated differential (oracle/fuzz.rs against stock
# Rust, dev profile) on a few thousand inputs per entry from a fixed seed.
# kmcheck.py names the binary ./check.sh built.
differential = os.environ.get('PORT_DIFFERENTIAL')
if differential:
    subprocess.run([differential, str(Path('audit.so').resolve()),
                    os.environ.get('PORT_MUTATE_INPUTS', {'cc': '1000', 'vl': '20000'}[prefix]), '1'],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=600)
if os.environ.get('KEEP_SURVIVORS'):
    out = Path(os.environ['KEEP_SURVIVORS'])/Path.cwd().name
    out.mkdir(parents=True, exist_ok=True)
    for f in ['audit.so','audit.lsrk']:
        shutil.copy(f,out)
print(idx+1,'vectors passed')
