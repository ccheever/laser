import os, subprocess, tempfile
from pathlib import Path
from replay import suite_for,fragment

name=os.environ['FAULT']
src=fragment(Path(name+'.lsrk'))
if name=='reason':
    src=fragment(Path('support.lsrk'))+src
if name=='lookup':
    src=fragment(Path('links.lsrk'))+fragment(Path('inspection.lsrk'))+src
if name=='status':
    src+=fragment(Path('vendor/core/admission.lsrk'))
    suite=suite_for('admission')
else:
    suite=suite_for(name)
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    Path(tmp,'suite.lsrk').write_text(src+'\n'+suite)
    subprocess.run([os.environ['LASER'],'build','suite.lsrk','--dev','--lean','--target=wasm32','-o','suite.wasm'],
                   cwd=tmp,env=dict(os.environ,LASER_CACHE_DIR=tmp+'/cache'),check=True)
    count=subprocess.check_output(['node',Path('oracle/wasm.js').resolve()],cwd=tmp)
    assert int(count)==suite.count('pub fn test_cp_admission_')>0
