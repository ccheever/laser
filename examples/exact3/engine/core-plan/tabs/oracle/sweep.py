"""Run a deterministic sample in isolated copies, preserving raw results."""
import csv, os, subprocess, sys, tempfile
from pathlib import Path

def sweep(root,work,laser):
    destination=work/'sample'
    destination.mkdir(exist_ok=True)
    env=dict(os.environ,CP_TABS_PARENT=str(root.parent))
    files=Path('join.txt').read_text().splitlines()
    for file in files:
        name=Path(file).stem
        if len(sys.argv)>2 and name not in sys.argv[2:]: continue
        log=destination/(name+'.tsv')
        cmd='if test -n "${LANE_ROOT:-}"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py trial '+name
        log.unlink(missing_ok=True)
        result=subprocess.run(['kmutate',file,'--root','.','--run',cmd,'--seed','1','--max','6','--out',log],env=env)
        assert result.returncode in (0,1) and log.is_file()
    results=[(destination/(Path(f).stem+'.tsv')).read_text().splitlines() for f in files]
    assert all(len(lines)>1 for lines in results)
    Path('oracle/sweep.tsv').write_text(results[0][0]+'\n'+''.join(line+'\n' for rows in results for line in rows[1:]))

    snapshot(files)

def snapshot(names):
    import hashlib,json,re
    paths=[Path(f) for f in names]+sorted(Path('oracle').glob('*.lsrk'))
    paths += [Path(p) for p in ('oracle/vectors.json','oracle/sweep.tsv')]
    hashes={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}
    info=subprocess.check_output([os.environ['LASER'],'--version'],text=True)
    pin=re.search(r'git=(\w+)',info)[1]
    Path('oracle/sweep.json').write_text(json.dumps(dict(compiler=pin,sha256=hashes),indent=2)+'\n')
    audit([])

def trial(name):
    import check
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        temp=Path(tmp)
        s=check.source(temp)+check.tests(name)
        (temp/'probe.lsrk').write_text(s)
        subprocess.run([check.laser,'build','probe.lsrk','--release','--lean','--target=wasm32',
                        '--wasm-ld-arg','-zstack-size=2097152','-o','suite.wasm'],cwd=temp,check=True)
        subprocess.run(['node',Path('oracle/wasm.js').resolve()],cwd=temp,check=True,timeout=60)


def audit(log):
    # Attach unchanged samples to this exact source and vector corpus.
    import hashlib,json
    names=Path('join.txt').read_text().splitlines()
    paths=[Path(f) for f in names]+sorted(Path('oracle').glob('*.lsrk'))
    paths += [Path(p) for p in ('oracle/vectors.json','oracle/sweep.tsv')]
    hashes={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}
    recorded=json.loads(Path('oracle/sweep.json').read_text())
    assert hashes==recorded['sha256'], 'The sweep source changed. Rerun ./check.sh sweep.'
    with Path('oracle/sweep.tsv').open() as file:
        rows=list(csv.DictReader(file,delimiter='\t'))
    for name in names:
        sample=[r for r in rows if r['file']==name]
        assert sample
        for row in sample:
            assert row['result']=='refused',row
            line=Path(name).read_text().splitlines()[int(row['line'])-1].strip()
            assert row['source']==line, (line,row)
        log.append(dict(command='./check.sh sweep '+Path(name).stem,compiler=recorded['compiler'],
                        seed=1,refused=len(sample),survived=0))

if __name__=='__main__': trial(sys.argv[2])
