"""Replay only the affected file's fixed inputs against a native development build."""
import ctypes as c
import json, os, re, shlex, subprocess, sys
from pathlib import Path
from mutants import Slice, differs
from replay import join
from selection import select

file=Path(os.environ['SCHEMA_FILE'])
orig=Path(os.environ['SCHEMA_ORIGINAL'])
cache=Path(os.environ['SCHEMA_CACHE'])
original=(orig/file).read_text().splitlines()
edited=file.read_text().splitlines()
changes=[i for i,(a,b) in enumerate(zip(original,edited),1) if a!=b]
assert len(changes)<=1 and len(original)==len(edited)
line=changes[0] if changes else 0

def check():
    body=join(Path('oracle/order').read_text().splitlines())
    limits=Path('oracle/boundaries.lsrk').read_text()
    # The default-literal path goes through invalid.lsrk on malformed JSON.
    # The slow stage also checks other entries that share these helpers.
    jobs=['module_schema_from_toml','protocol_schema_from_toml'] if file.stem.startswith('toml') else ['parse_read']
    boundary='test_ms_limit_'+file.stem
    private=[boundary] if 'pub fn '+boundary+'(' in limits else []
    src=select(body+'\n'+limits,jobs+private)
    Path('quick.lsrk').write_text(src)
    def run(*cmd):
        subprocess.run(cmd,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,check=True,timeout=300)
    run(os.environ['LASER'],'build','quick.lsrk','--dev','--emit-abi','.', '--static-lib','libquick.a')
    run(*shlex.split(os.environ.get('CC') or 'clang'),'-shared','-fPIC','-ffp-contract=off','-O0','quick.c','-o','quick.so','-lm')
    lib=c.CDLL(str(Path('quick.so').resolve()))
    for name in private:
        status=c.c_uint8()
        fn=getattr(lib,'laser_'+name)
        fn.argtypes=[c.POINTER(c.c_uint8)]
        fn.restype=c.c_uint32
        if fn(c.byref(status)) or status.value!=1:
            return name
    cases=[json.loads(s) for s in Path('oracle/vectors.jsonl').read_bytes().splitlines()]
    for job in jobs:
        fn=getattr(lib,'laser_ms_'+job)
        signature=re.search(r'pub fn ms_'+job+r'\(([^)]*)\)',src)[1]
        kinds=[4 if k=='u32' else 1 for k in re.findall(r'Slice\[(u8|u32)\]',signature)[1:]]
        fn.argtypes=[Slice]*(len(kinds)+1)+[c.POINTER(c.c_int64)]
        fn.restype=c.c_uint32
        selected=[(i,v) for i,v in enumerate(cases) if v[0]==job]
        assert selected
        for i,v in selected:
            if differs(fn,v,kinds):
                return f'test_ms_{job}_{i}'
    return None

try:
    failed=check()
except (subprocess.SubprocessError,OSError):
    if not line:raise
    # A build error isn't a caught fault. Defer to the three-arm stage.
    sys.exit(0)
if failed:
    if not line:raise AssertionError(('unchanged file failed',file,failed))
    with (cache/'outcomes').open('a') as f:
        print(file,line,'failed',1,1,edited[line-1].encode().hex(),failed,file=f)
    sys.exit(1)
