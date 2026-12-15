"""Mutate each implementation separately and replay inside its copy."""
from pathlib import Path
import csv, os, subprocess as sp, sys, tempfile
import build, capture, harvest, pilot, vectors

def parts(file):
    if file in ['channel','record','windows']:
        return ['channel','record','windows'],Path('oracle/endpoints.lsrk').read_text()
    if file=='forecast':
        return [file],''.join(vectors.forecast(Path.cwd()))
    if file=='ledger':
        return [file],''.join(harvest.ledger_cases(Path('oracle')))
    cases=capture.drive_case(Path.cwd())+Path('oracle/branches.lsrk').read_text()
    return Path('order').read_text().splitlines(),cases

def small(file):
    files,cases=parts(file)
    return '\n'.join([Path(n+'.lsrk').read_text() for n in files]+[cases])

def key(r):
    return tuple(r[k] for k in ('file','line','was','became','source'))

def results(tmp,file):
    with Path('mutation-survivors.tsv').open() as src:
        equivalent={key(r):r['reason'] for r in csv.DictReader(src,delimiter='\t') if r['reason']}
    with (tmp/(file+'.tsv')).open() as data:
        rows=list(csv.DictReader(data,delimiter='\t'))
    assert rows
    for r in rows:
        assert r['file']==file+'.lsrk'
        assert Path(r["file"]).read_text().splitlines()[int(r["line"])-1].strip()==r["source"]
        if r['result']=='SURVIVED':
            assert key(r) in equivalent,r
            r['reason']=equivalent[key(r)]
        else:
            assert r['result']=='refused',r
    return rows

def mutations(tmp,files=None,exe=None):
    result={}
    exe=exe or pilot.make(tmp)
    for file in files or [n for n in Path('order').read_text().splitlines() if not n.startswith('vendor/')]:
        tsv=tmp/(file+'.tsv')
        names,tests=parts(file)
        assert file in names
        cases=tmp/(file+'-cases.lsrk')
        cases.write_text(tests)
        command=('if test -n "$GM_SHELL_ENV"; then . "$GM_SHELL_ENV"; fi; exec "$GM_PILOT" '
                 +' '.join(n+'.lsrk' for n in names)+' "$GM_CASES"')
        cmd=['kmutate',file+'.lsrk','--root','.', '--max','40','--seed','1','--out',str(tsv),'--run',command]
        print(*cmd,flush=True)
        p=sp.run(cmd,stdout=sp.PIPE,stderr=sp.STDOUT,text=True,
                 env=dict(os.environ,GM_PILOT=str(exe),GM_CASES=str(cases)))
        print(p.stdout,flush=True)
        (tmp/(file+'.log')).write_text(p.stdout)
        try:
            rows=results(tmp,file)
            survived=sum(r['result']=='SURVIVED' for r in rows)
            assert p.returncode==0 or (p.returncode==1 and survived),p.returncode
            assert f"{len(rows)} seeded" in p.stdout
            result[file]=0
        except (OSError,AssertionError) as e:
            print("mutation audit failed",file,e,flush=True)
            result[file]=1
    return result

if __name__=='__main__':
    if sys.argv[1]=='all':
        outcomes=mutations(Path(os.environ['TMPDIR']),sys.argv[2:])
        print(outcomes)
        sys.exit(any(outcomes.values()))
    else:
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'check.lsrk'
            path.write_text(small(sys.argv[1]))
            sys.exit(sp.run([os.environ['GM_PILOT'],path]).returncode)
