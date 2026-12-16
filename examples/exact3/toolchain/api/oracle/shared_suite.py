"""Build the same standalone consumer from only the vendor directory and test fixtures."""
import ctypes
import json
import os
from pathlib import Path
import re
import subprocess
import sys

def literal(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in s.encode())+'"'

def suite(root):
    lib='\n'.join(p.read_text() for p in sorted((root/'shared').glob('*.lsrk')))
    src=lib+'\n'+(root/'oracle/shared_tests.lsrk').read_text()
    for i,line in enumerate((root/'oracle/shared.jsonl').read_bytes().splitlines()):
        op,t,expected=json.loads(line)
        args=f't: {literal(t)}, expected: {literal(expected)}'
        if op in ('display','debug'):
            args+=', debug: '+str(op=='debug').lower()
            op='refusal'
        if op in ('manifest','error'):
            args+=', error: '+str(op=='error').lower()
            op='manifest'
        if op in ('head','message'):
            args+=', message: '+str(op=='message').lower()
            op='head'
        src+=f'\npub fn test_tc_shared_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn tc_sample_{op}({args})\n'
    return lib,src

if __name__=='__main__':
    lib,src=suite(Path(sys.argv[1]) if len(sys.argv)>1 else Path.cwd())
    Path('shared.lsrk').write_text(lib)
    Path('shared_vectors.lsrk').write_text(src)
    if len(sys.argv)==1:
        subprocess.run([os.environ['LASER'],'build','shared_vectors.lsrk','--dev','--lean','--force-all-checks','--emit-abi','.'],check=True,stdout=subprocess.DEVNULL)
        subprocess.run(['clang','-O0','-shared','-fPIC','-ffp-contract=off','shared_vectors.c','-o','shared_vectors.so'],check=True)
        so=ctypes.CDLL('./shared_vectors.so')
        for name in re.findall(r'^pub fn (test_\w+)\(',src,re.M):
            ok=ctypes.c_bool()
            if getattr(so,'laser_'+name)(ctypes.byref(ok)) or not ok.value:
                sys.exit('failed '+name)
