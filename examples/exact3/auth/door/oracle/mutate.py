"""Compare the current K with committed replay inputs in a private build."""
from pathlib import Path
import os,sys,tempfile,subprocess,json
from join import join, prepare, direct_tests
source=join()
from replay import replay
tests=direct_tests()+replay(Path('oracle/vectors.tsv').read_text())
suite=source+tests
if len(sys.argv)>1:
    from focus import focused
    suite=focused(suite,Path(sys.argv[1]).read_text())
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
    prepare(Path(d))
    src=Path(d)/'mutant.lsrk'
    src.write_text(suite)
    wasm=Path(d)/'mutant.wasm'
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--lean','--release','-o',wasm],check=True,stdout=subprocess.DEVNULL)
    count=subprocess.check_output(['node','oracle/wasm.cjs',wasm],text=True)
    assert int(count)==suite.count('pub fn test_')
