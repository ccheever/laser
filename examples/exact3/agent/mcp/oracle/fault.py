"""Fast native mutation gate. Build the actual copied K and read frozen vectors."""
import gzip
import json
import os
from pathlib import Path
import re
import struct
import sys
import subprocess
import tempfile

from join import join
import vectors
import boundaries

def records():
    def word(n): return struct.pack('=I',n)
    def string(x):
        b=x.encode()
        return word(len(b))+b
    def state(st): return struct.pack('=12Q',*st)
    def data(name): return json.loads(gzip.decompress(Path('oracle/'+name+'.json.gz').read_bytes()))
    steps=data('steps')
    yield word(len(steps))
    for p,st,tag,expected in steps:
        yield string(p)+state(st)+word(tag)+string(expected)
    _,packets=data('sessions')
    errors=vectors.load(Path('oracle/errors.jsonl'))
    yield word(len(packets)+len(errors))
    for p,st,expected in packets:
        yield word(st is None)+string(p)+string(expected)+(state(st) if st else b'')
    code=1
    for row in errors:
        if len(row)==1:
            code+=1
            yield word(code)+string('')+string(row[0])
        else:
            yield word(1)+string(row[0])+string(row[1])
    limits=Path('oracle/vectors.txt').read_text().splitlines()
    yield word(len(limits))
    for row in limits:
        listing,n,expected=row.split()
        yield struct.pack('=IQI',listing=='true',int(n),int(expected))

def main():
    src=join()+Path('oracle/replay.lsrk').read_text()+Path('oracle/edges.lsrk').read_text()+boundaries.cases()
    src=re.sub(r'^fn (mcp_replay|mcp_rejected|mcp_rendered)\(',r'pub fn \1(',src,flags=re.M)
    tests=re.findall(r'^pub fn (test_\w+)\(\) -> bool:',src,re.M)
    driver=Path('oracle/fault.c').resolve()
    with tempfile.TemporaryDirectory() as tmp:
        w=Path(tmp)
        (w/'fault.lsrk').write_text(src)
        (w/'checks.h').write_text('static int private_checks(void) { bool ok;\n'+
            ''.join(f'if(laser_{name}(&ok)||!ok) {{printf("FAIL {name}\\n");return 1;}}\n' for name in tests)+'return 0;}\n')
        coverage=sys.argv[1:]==['--coverage']
        compile_args=[] if coverage else ['--static-lib','libfault.a']
        subprocess.run([os.environ['LASER'],'build','fault.lsrk','--dev','--lean',
                        '--emit-abi','abi',*compile_args],cwd=w,check=True,stdout=subprocess.DEVNULL)
        unit='libfault.a'
        if coverage:
            # Separate diagnostic build. Preserve the compiler output and add
            # first-entry markers to a temporary copy of the generated C.
            def mark(match):
                return match[0]+' static int seen=0; if (!seen) {seen=1; puts("'+match[1]+'");}'
            code=(w/'abi/fault.c').read_text()
            marked=re.sub(r'^(?:static )?uint32_t laser_(mcp_\w+)\(.*\) [{]',mark,code,flags=re.M)
            unit='marked.c'
            (w/unit).write_text('#include <stdio.h>\n'+marked)
        subprocess.run(['clang','-std=c11','-ffp-contract=off','-Iabi','-I.',driver,unit,'-lm','-o','replay'],cwd=w,check=True)
        proc=subprocess.run(['./replay'],cwd=w,input=b''.join(records()),timeout=60 if coverage else 8,
                            stdout=subprocess.PIPE if coverage else None)
        if coverage:
            declared=set(re.findall(r'^(?:pub )?fn (mcp_\w+)\(',join(),re.M))
            visited=set(proc.stdout.decode().splitlines())
            assert not proc.returncode,proc.stdout[-500:]
            assert declared and not declared-visited,sorted(declared-visited)
            print('matched',len(declared),'MCP function entries')
        raise SystemExit(proc.returncode)

if __name__=='__main__':
    main()
