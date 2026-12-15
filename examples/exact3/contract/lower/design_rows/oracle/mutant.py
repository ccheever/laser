from check import *
import tempfile
with tempfile.TemporaryDirectory(dir=work) as path:
    p=Path(path)
    shutil.copyfile(parent/'types.lsrk',p/'types.lsrk')
    k=source()
    tests=emit(k,(here/'vectors.jsonl').read_text())+'\n'+(here/'negative.lsrk').read_text()
    (p/'suite.lsrk').write_text(k+tests)
    print(run(laser,'test','suite.lsrk','--pilot-fuel','200000000',cwd=p))
