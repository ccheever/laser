"""Rejoin a kmutate copy and run its committed vectors and private tests."""
import ctypes as c
import json, os, re, subprocess, sys
from pathlib import Path

class Slice(c.Structure):
    _fields_ = [('ptr', c.c_void_p), ('length', c.c_uint32)]

def compare(lib,p,tests,rows,verbose=False):
    for test in tests:
        ok=c.c_bool()
        if getattr(lib,'laser_'+test)(c.byref(ok)) or not ok.value:
            print('failed',test)
            return False
    run=getattr(lib,'laser_'+p+'_run')
    mem=c.create_string_buffer(4*262144)
    tmp=c.create_string_buffer(65536)
    dst=c.create_string_buffer(65536)
    def call(data,store,cap):
        n=c.c_uint64()
        status=run(Slice(c.addressof(data),len(data)-1), Slice(c.addressof(mem),store),
                   Slice(c.addressof(tmp),65536),Slice(c.addressof(dst),cap),c.byref(n))
        return status,n.value
    good=True
    for i,(line,answer) in enumerate(rows):
        data=c.create_string_buffer(line)
        want=None if answer is None else answer.encode()
        status,n=call(data,262144,65536)
        if status or n!=(0 if want is None else len(want)+1) or (n and dst[:n-1]!=want):
            print('difference',i,line[:60],want and want[:120],n,dst[:min(n,121)-1] if n else None)
            if not verbose:return False
            good=False
        if want:
            if call(data,262144,len(want)-1)!=(0,len(want)+1):return False
            if call(data,0,65536)!=(0,2**64-1):return False
    return good

def vectors(path):
    # Split off the final JSON string without normalizing the raw input.
    for row in path.read_bytes().splitlines():
        m=re.search(rb',(null|"(?:[^"\\]|\\.)*")\]$',row)
        yield row[1:m.start()],json.loads(m[1])

if __name__=='__main__':
    script=Path('oracle/check.py').read_text()
    p=re.search(r"^p='(\w+)'",script,re.M)[1]
    files=re.search(r"^files='(.*?)'",script,re.M)[1].split()
    files+=['codec_tests']
    if p=='sv': files+='expect receipt_tests quadrants receipt_more scope_tests'.split()
    from base import reader
    program=reader(Path.cwd())+'\n'.join(Path(f+'.lsrk').read_text() for f in files)
    Path('probe.lsrk').write_text(program)
    subprocess.run([os.environ['LASER'],'build','probe.lsrk','--dev','--lean','--force-all-checks','--emit-abi','.'],check=True,stdout=subprocess.DEVNULL)
    subprocess.run(['clang','-O0','-shared','-fPIC','-ffp-contract=off','probe.c','-o','probe.so'],check=True)
    tests=re.findall(r'^pub fn (test_\w+)\(',program,re.M)
    ok=compare(c.CDLL('./probe.so'),p,tests,vectors(Path('oracle/vectors.jsonl')))
    sys.exit(0 if ok else 1)
