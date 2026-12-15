"""Build a two-file kmutate root per module to avoid copying thousands of files.

The module remains plain K. Each trial rejoins that copy to the same provider
sources, siblings, test bodies and committed vectors used by check.sh mutant.
"""
import base64, zlib, shutil

def prepare(root, work, names, source, stack):
    oracle=root/'oracle'
    shared=(oracle/'focus.py').read_text()
    wasm=(oracle/'wasm.mjs').read_text()
    for stem in names:
        module=root/(stem+'.lsrk')
        code=module.read_text()
        assert source.count(code)==1,module
        before,after=source.split(code)
        dest=work/stem
        dest.mkdir()
        shutil.copyfile(module,dest/module.name)
        packed=base64.b64encode(zlib.compress((before+after).encode(),1))
        driver=shared+f'''
from pathlib import Path
import os, base64, zlib, subprocess
module=Path({module.name!r}).read_text()
rest=zlib.decompress(base64.b64decode({packed!r})).decode()
program=rest[:{len(before)}]+module+rest[{len(before)}:]
subset,expected=focus(module,program)
Path('tests.lsrk').write_text(subset)
subprocess.run([os.environ['LASER'],'build','tests.lsrk','--lean','--release','--target=wasm32',*{stack!r}],check=True)
count=subprocess.check_output(['node','--input-type=module','-e',{wasm!r}],text=True)
assert int(count)==expected>0
'''
        (dest/'trial.py').write_text(driver)
