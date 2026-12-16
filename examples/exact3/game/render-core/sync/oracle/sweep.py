"""Reuse the exact Rust replay suffix for one bounded mutation pass."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def hash_file(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def replay():
    directory=Path.cwd()
    src=(directory/'unit.lsrk').read_text()
    part=directory/'mutant.lsrk'
    original=(directory/'original').read_text()
    assert src.count(original)==1
    (directory/'tests.lsrk').write_text(src.replace(original,part.read_text())+(directory/'suite').read_text())
    subprocess.run([os.environ['LASER'],'build','tests.lsrk','--release','--lean','--target=wasm32',
                    '-o','tests.wasm'],check=True)
    subprocess.run(['node','wasm.js'],check=True)


def sweep(file,test):
    group=Path.cwd()
    original=(group/file).read_text()
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as folder:
        path=Path(folder)
        src=(test/'unit.lsrk').read_text() if (test/'unit.lsrk').exists() else (test/'operations.lsrk').read_text()
        suite=(test/'tests.lsrk').read_text()
        assert suite.startswith(src) and src.count(original)==1
        (path/'unit.lsrk').write_text(src)
        (path/'suite').write_text(suite[len(src):])
        (path/'original').write_text(original)
        (path/'mutant.lsrk').write_text(original)
        (path/'wasm.js').write_bytes((group.parent/'oracle/schedule/wasm.js').read_bytes())
        (path/'sweep.py').write_bytes(Path(__file__).read_bytes())
        name=Path(file).stem
        results=group/'oracle/sweeps'
        results.mkdir(exist_ok=True)
        out=results/(name+'.tsv')
        cmd='if test -f "$LANE_ROOT/lane-env.sh"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 sweep.py'
        proc=subprocess.run(['kmutate','mutant.lsrk','--root','.', '--max','40','--jobs','1','--timeout','10','--run',cmd,
                             '--out',str(out)],cwd=path,env=dict(os.environ,TMPDIR=str(path.parent)))
        assert out.is_file()
        meta={'file':file,'compiler':os.environ['K_PIN'],'exit':proc.returncode,
              'hashes':{f.name:hash_file(f) for f in path.iterdir() if f.is_file()}}
        (results/(name+'.json')).write_text(json.dumps(meta,sort_keys=True,indent=2)+'\n')


if len(sys.argv)==1:
    replay()
else:
    sweep(sys.argv[1],Path(sys.argv[2]))
