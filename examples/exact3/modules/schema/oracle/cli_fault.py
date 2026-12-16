"""Replay only the shared local release tests in a kmutate copy."""
import ctypes as c
import json,os,re,shlex,subprocess,sys
from pathlib import Path
from cli_cases import program

laser=os.environ['LASER']
src=program()
tests=re.findall(r'(?m)^pub fn (test_cli_\w+)\(',src)
assert tests
Path('trial.lsrk').write_text(src)
fast=sys.argv[1:]==['quick']
key=Path('shared/local_release.lsrk')
before=(Path(os.environ['SCHEMA_ORIGINAL'])/key).read_bytes().splitlines()
after=key.read_bytes().splitlines()
diff=[i for i,(a,b) in enumerate(zip(before,after),1) if a!=b]
assert len(before)==len(after) and len(diff)<=1
def refused(name):
    assert diff and name in tests
    with (Path(os.environ['SCHEMA_CACHE'])/'witnesses').open('a') as f:
        print(diff[0],name,'dev' if fast else 'three-arm',after[diff[0]-1].hex(),file=f)
    sys.exit(1)

if fast:
    try:
        for cmd in [[laser,'build','trial.lsrk','--dev','--emit-abi','.', '--static-lib','libtrial.a'],
                    [*shlex.split(os.environ.get('CC') or 'clang'),'-shared','-fPIC','-O0','-ffp-contract=off','trial.c','-o','trial.so','-lm']]:
            subprocess.run(cmd,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,timeout=300)
        lib=c.CDLL(str(Path('trial.so').resolve()))
        for name in tests:
            fn=getattr(lib,'laser_'+name)
            fn.argtypes=[c.POINTER(c.c_uint8)]
            fn.restype=c.c_uint32
            status=c.c_uint8()
            if fn(c.byref(status)) or status.value!=1:refused(name)
    except (subprocess.SubprocessError,OSError):
        if not diff:raise
        # Only an observed test failure can count. Fall through to --run.
else:
    p=subprocess.run([laser,'test','trial.lsrk','--native-timeout-ms','3600000','--json'],capture_output=True)
    r=json.loads(p.stdout)
    entry,=r['entries']
    assert entry['status']=='complete' and not r['entry_errors'] and not r['fuel_exhausted']
    assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert r['passed']+r['failed']==len(tests)
    if p.returncode==1 and r['failed']:
        refused(next(t['name'] for t in entry['tests'] if t['status']=='failed'))
    assert p.returncode==0 and r['ok']
