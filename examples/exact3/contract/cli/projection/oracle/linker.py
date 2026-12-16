"""Keep the three laser test arms when lld cannot parse the host SDK."""
import os, shutil, subprocess
from pathlib import Path

def probe(work):
    clang=shutil.which('clang')
    def link(flags):
        return subprocess.run([clang,'-x','c',*flags,'-','-o','link-probe'],cwd=work,
                              input='int main(void){return 0;}\n',text=True,capture_output=True)
    result=link(['-fuse-ld=lld'])
    if result.returncode==0:
        return {'linker':'lld'}
    # Only the known TAPI mismatch warrants changing the linker. Do not
    # retry failed tests or strip sanitizer, target or optimization flags.
    if 'unknown architecture' not in result.stderr or 'libSystem.tbd' not in result.stderr:
        raise RuntimeError(result.stderr)
    control=link([])
    if control.returncode:raise RuntimeError(control.stderr)
    return {'linker':'clang default','reason':'lld cannot read libSystem.tbd architecture'}

def test_env(work,decision):
    env=os.environ.copy()
    if decision['linker']=='lld':return env
    shim=work/'native-link'
    shim.mkdir(exist_ok=True)
    env['PROJECTION_CLANG']=shutil.which('clang')
    driver=shim/'clang'
    driver.write_text("""#!/usr/bin/env python3
import os, sys
clang=os.environ['PROJECTION_CLANG']
os.execv(clang,[clang]+[a for a in sys.argv[1:] if a!='-fuse-ld=lld'])
""")
    driver.chmod(0o755)
    env['PATH']=str(shim)+os.pathsep+env['PATH']
    return env

def tested(report,path):
    assert report['ok'] and report['test_report_version']==2
    assert not report['entry_errors'] and not report['fuel_exhausted']
    assert report['arms']==['native-o3','native-asan-ubsan','pilot']
    entry,=report['entries']
    assert entry['path']==path and entry['status']=='complete'
    assert len(entry['tests'])==report['passed']>0
    assert all(test['status']=='passed' for test in entry['tests'])
