"""Compare the current K with committed replay inputs in a private build."""
from pathlib import Path
import os,sys,tempfile,subprocess,json
from join import join
source=join()
helpers=Path('oracle/check.py').read_text()
exec(helpers[helpers.index('def lit('):helpers.index('from join import join')])
tests=Path('oracle/private.lsrk').read_text()+replay(Path('oracle/vectors.tsv').read_text())
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
    src=Path(d)/'mutant.lsrk'
    src.write_text(source+tests)
    wasm=Path(d)/'mutant.wasm'
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--lean','--release','-o',wasm],check=True,stdout=subprocess.DEVNULL)
    count=subprocess.check_output(['node','oracle/wasm.cjs',wasm],text=True)
    assert int(count)==tests.count('pub fn test_')
