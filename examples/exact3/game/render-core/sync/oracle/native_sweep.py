"""Sweep the native owner entry with the same method sequence as owner_check."""
from pathlib import Path
import subprocess, os, tempfile, hashlib, json

root=Path.cwd()
if 'KMUTATE_ROOT' in os.environ:
    source=Path('input').read_text().replace(Path('owner').read_text(),Path('owner.lsrk').read_text())
    Path('rcsync.lsrk').write_text(source)
    subprocess.run([os.environ['LASER'],'build','rcsync.lsrk','--release','--lean','--owner','RcSyncSession',
                    '--emit-abi','bindings','--static-lib','librcsync.a'],check=True)
    subprocess.run(['rustc','--edition=2021','-O','owner.rs','-Lnative=.','-lstatic=rcsync','-o','probe'],check=True)
    subprocess.run(['./probe'],check=True)
else:
    import session
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        path=Path(tmp)
        (path/'input').write_text(session.source(True))
        for name in ['owner','owner.lsrk']:
            (path/name).write_bytes((root/'native/owner.lsrk').read_bytes())
        for name in ['native_sweep.py','owner.rs']:
            (path/name).write_bytes((root/'oracle'/name).read_bytes())
        out=root/'oracle/sweeps/owner.tsv'
        cmd='if test -f "$LANE_ROOT/lane-env.sh"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 native_sweep.py'
        proc=subprocess.run(['kmutate','owner.lsrk','--root','.', '--max','40','--jobs','1','--timeout','15','--run',cmd,
                             '--out',str(out)],cwd=path,env=dict(os.environ,TMPDIR=str(path.parent)))
        assert out.is_file()
        out.with_suffix('.json').write_text(json.dumps(dict(compiler=os.environ['K_PIN'],exit=proc.returncode,
            hashes={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in path.iterdir() if f.is_file()}),
            sort_keys=True,indent=2)+'\n')
