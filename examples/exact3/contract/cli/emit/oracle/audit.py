from pathlib import Path
import os,sys,shutil,subprocess,gzip
from join import assemble
from vectors import diagnostics, tests,read,invalid

def stage(work,folder):
    d=work/folder
    d.mkdir(exist_ok=True)
    files=Path('order').read_text().split()
    prelude=assemble(d,[])
    for f in files: shutil.copyfile(f,d/f)
    (d/'header').write_text(prelude)
    (d/'order').write_text(' '.join(files))
    cases=read(gzip.decompress(Path('oracle/vectors.jsonl.gz').read_bytes()))
    cases.extend(diagnostics())
    (d/'tests').write_text(Path('oracle/protocol.lsrk').read_text()+''.join(tests(cases))+''.join(invalid(cases)))
    return d,files

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).parent/'emit'
    d,files=stage(work,'audit_retry' if sys.argv[1:] else 'audit')
    if sys.argv[1:]: files=sys.argv[1:]
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat header $(cat order) tests > trial.lsrk && "$LASER" test trial.lsrk --pilot-fuel 20000000 --json'
    for f in files:
        if f in ('declarations.lsrk','escapes.lsrk'): continue
        dest=work/(f+'.tsv')
        dest.unlink(missing_ok=True)
        args=['kmutate',f,'--root','.','--max','2','--run',cmd,'--out',str(dest)]
        print(' '.join(args),flush=True)
        result=subprocess.run(args,cwd=d)
        print(f,result.returncode,flush=True)
        if result.returncode not in (0,1) or not dest.exists(): raise RuntimeError(f)
