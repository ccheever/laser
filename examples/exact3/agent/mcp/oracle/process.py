"""Compare the executable's status and both byte streams at the same paths."""
import os
from pathlib import Path
import subprocess
import sys

def compare(stage):
    root = Path(os.environ['RUST_TREE']).resolve()
    target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
    binary = Path(os.environ['MCP_EXECUTABLE'])
    work = target/'mcp'
    notes = str(root/'apps/notes')
    manifest = ['manifest', notes]
    cases = [manifest+['--projection',name]
             for name in 'manifest public mcp webmcp apple android bogus'.split()]
    cases.extend([[], ['unknown'], ['manifest'], ['manifest', '--bad'], manifest,
                  manifest+['--bad'], manifest+['--projection'],
                  manifest+['--projection','--bad'],
                  manifest+['--projection','mcp','--projection','apple'],
                  ['manifest',str(work/'empty'/'missing'/'app'/'dir')], ['manifest',str(work/'empty')],
                  ['dev-preflight'], ['dev-preflight','--bad'],
                  ['dev-preflight',str(work/'empty'/'no-such-dir')]])
    sink = work/'process'
    sink.mkdir(exist_ok=True)
    for i,argv in enumerate(cases):
        p = subprocess.run([binary,*argv],cwd=work,capture_output=True,input=b'')
        assert p.returncode in [0,2], (argv,p.stderr[:200])
        for field in ('returncode','stdout','stderr'):
            path = sink/f'{i}.{field}'
            value = getattr(p,field)
            if field=='returncode':
                value = str(value).encode()
            if stage=='capture':
                path.write_bytes(value)
            else:
                assert value==path.read_bytes(), (argv,field,value[:200],path.read_bytes()[:200])
    print(f'{stage} {len(cases)} process cases')

if __name__=='__main__':
    compare(sys.argv[1])
