from pathlib import Path
import shutil
import os

root = Path(__file__).resolve().parents[1]
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'driver'
work.mkdir(exist_ok=True,parents=True)
lower = root/'vendor/contract/lower'

def compile_call():
    # The Wasm root cannot expose an arena parameter. Internalize just
    # that function when joining the shared implementation.
    source=(root.parent/'shared/compile_call.lsrk').read_text()
    return source.replace('pub fn cli_compile_warnings(', 'fn cli_compile_warnings(')

def stage():
    latest = max((root/'../../../base/snapshot').glob('[0-9]*'))
    for f in sorted((root/'vendor/base').glob('*.lsrk')):
        assert f.read_bytes()==(latest/f.name).read_bytes(), f
        print(f.name, latest.name)
        shutil.copy(f, work)
    shutil.copy(root/'step.lsrk',work)
    shutil.copy(lower/'types.lsrk', work)
    source = 'from "types.lsrk" import ClDiagnostic\n'
    for name in ['bytes','error','warning_rank']:
        source += (lower/(name+'.lsrk')).read_text()+'\n'
    (work/'lower.lsrk').write_text(source)
    syntax=root/'vendor/contract/syntax'
    imports='''from "number.lsrk" import base_digits
from "radix.lsrk" import base_nibble
from "text.lsrk" import base_compare, base_scalar, base_validate
'''
    (work/'launch.lsrk').write_text(imports+'\n'.join((syntax/(n+'.lsrk')).read_text() for n in ('shared','text','lib','tool','launch')))
    shutil.copy(root.parent/'shared.lsrk',work)
    shutil.copy(root.parent/'shared/diagnostics.lsrk',work)
    import shape
    shared=compile_call()+'\n'+shape.prefix()
    files = [shared,'from "diagnostics.lsrk" import cli_diagnostic'] + [(root/(n+'.lsrk')).read_text() for n in (root/'order').read_text().split()]
    (work/'driver.lsrk').write_text(join(files))

def join(files):
    lines='\n'.join(files).splitlines()
    modules={}
    for line in lines:
        if line.startswith('from '):
            path,names=line.split(' import ')
            modules.setdefault(path,{}).update(dict.fromkeys(names.split(', ')))
    imports=[path+' import '+', '.join(names) for path,names in modules.items()]
    return '\n'.join(imports+[l for l in lines if not l.startswith('from ')])+'\n'

if __name__ == '__main__':
    stage()
