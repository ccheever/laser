"""Build and run the unchanged replay suite in each kmutate working copy."""
import csv, os, shlex
from pathlib import Path as P
import shutil, subprocess, sys, tempfile

def trial():
    from stage import stage
    from check import replay
    from vectors import replay as cases
    group=P(os.environ["MODULES_ROOT"])
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temp:
        d=P(temp)
        for p in P('vendor/base').glob('*/*.lsrk'): shutil.copy(p,d)
        shutil.copy(group.parent/'types.lsrk',d)
        tests='\n'.join([*replay(),*cases(),P('oracle/private.lsrk').read_text()])
        code=stage(d,group)+'\n'+tests
        src=d/'replay.lsrk'
        src.write_text(code)
        wasm=d/'replay.wasm'
        # The dev profile keeps every run-time check and halves the build time of a trial.
        subprocess.run([os.environ['LASER'],'build',src,'--lean','--dev','--target=wasm32','-o',wasm],check=True)
        subprocess.run(['node','oracle/wasm.mjs',wasm,str(tests.count('pub fn test_'))],check=True,timeout=15)

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def table(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def sample(source,count,directory):
    os.environ['MODULES_ROOT']=str(P.cwd())
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py --trial'
    print(source.name,count,flush=True)
    target=directory/(source.stem+'.tsv')
    target.unlink(missing_ok=True)
    args=['kmutate',source.name,'--root','.', '--run',command,'--jobs','1','--seed','1241',
          '--max',str(count),'--out',str(target)]
    status=subprocess.run(args).returncode
    rows=table(target)
    assert len(rows)==count,source
    same={key(row) for row in table(P('mutation-survivors.tsv')) if row['reason'].strip()}
    bad=[r for r in rows if r['result']!='refused']
    failed=any(r['result']!='SURVIVED' or key(r) not in same for r in bad) or (not bad and status!=0)
    return dict(command=shlex.join(args).replace(os.environ['TMPDIR'],'$TMPDIR'),
                exit=status,failed=failed,rows=rows)

def recheck(tmp):
    """Repeat the complete seeded sample for each file with a new survivor."""
    initial=table(P('oracle/publication-initial.tsv'))
    same={key(row) for row in table(P('mutation-survivors.tsv')) if row['reason'].strip()}
    pending={r['file'] for r in initial if r['result']!='refused' and key(r) not in same}
    directory=tmp/'recheck'
    directory.mkdir(exist_ok=True)
    results=[]
    for name in sorted(pending):
        assert P(name).name==name and name.endswith('.lsrk')
        before=[key(r) for r in initial if r['file']==name]
        result=sample(P(name),len(before),directory)
        assert before==[key(r) for r in result['rows']],name
        results.append(result)
    return results

if __name__=='__main__':
    if '--trial' in sys.argv: trial()
    else:
        from sampling import retained
        old,_=retained()
        failed=False
        for source in sorted(P.cwd().glob('*.lsrk')):
            if source.name in old: continue
            deep=source.name in ('message.lsrk','common.lsrk')
            count=40 if deep else int(sys.argv[1]) if len(sys.argv)>1 else 1
            failed |= sample(source,count,P(os.environ['TMPDIR']))['failed']
        sys.exit(int(failed))
