"""Run kmutate on a small isolated module graph and verify cached inputs."""
import csv,hashlib,os,shutil,subprocess,tempfile
from pathlib import Path


def inputs(name):
    files=[name,'oracle/selector.in','oracle/wasm.js','oracle/vectors.jsonl','oracle/sweep.py',
           '../types.lsrk','../schedule/admission.lsrk']
    digest=hashlib.sha256(subprocess.check_output([os.environ['LASER'],'--version']))
    for file in files:
        digest.update(hashlib.sha256(Path(file).read_bytes()).digest())
    return digest.hexdigest()


def sweep(name):
    dest=Path('oracle')/(name+'.tsv')
    key=dest.with_suffix('.sha256')
    expected=inputs(name)
    if not dest.exists() or not key.exists() or key.read_text().strip()!=expected:
        with tempfile.TemporaryDirectory() as d:
            for file in [name,'oracle/wasm.js','oracle/vectors.jsonl','../types.lsrk']:
                shutil.copy(file,d)
            shutil.copy('../schedule/admission.lsrk',Path(d)/'schedule.lsrk')
            command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                     '"$LASER" build '+name+' --dev --lean --target=wasm32 -o check.wasm && '
                     'node wasm.js check.wasm vectors.jsonl')
            # The location selector lives beside the simulator in this test root.
            if name=='simulate.lsrk':
                with (Path(d)/name).open('a') as f:
                    f.write(Path('oracle/selector.in').read_text())
            args=['kmutate',name,'--root','.', '--run',command, '--max','40','--jobs','1',
                  '--timeout','300','--out',str(dest.resolve())]
            p=subprocess.run(args,cwd=d)
            assert p.returncode in (0,1) and dest.exists()
            key.write_text(expected+'\n')
    rows=list(csv.DictReader(dest.open(),delimiter='\t'))
    assert rows and all(r['result'] in ('SURVIVED','refused') for r in rows)
    return rows

if __name__=='__main__':
    print(len(sweep('simulate.lsrk')))
