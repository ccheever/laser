"""Mutation checks for the TOML projection and the invocation boundary."""
import hashlib,sys,os,csv,tempfile,json,shutil,subprocess
from pathlib import Path
import modules

def check(name):
    with tempfile.TemporaryDirectory() as tmp:
        d=Path(tmp)
        modules.stage(d)
        (d/'defects.lsrk').unlink()
        selected=['rows','format','escapes','shape','observation',name]
        for x in selected: shutil.copy(x+'.lsrk',d)
        shutil.copy('oracle/extra.lsrk',d)
        shutil.copy('oracle/last_sweep.py',d)
        shutil.copy('oracle/modules.py',d)
        h=hashlib.sha256(os.environ['K_PIN'].encode())
        for p in sorted(d.iterdir()): h.update(p.read_bytes())
        key=h.hexdigest()
        path=Path(f'oracle/{name}.tsv')
        cache=path.with_suffix('.sha256')
        cmd=['kmutate',name+'.lsrk','--root','.','--run',f'python3 -B last_sweep.py {name}',
             '--max','10','--jobs','2','--timeout','180','--out','result.tsv']
        if not cache.exists() or cache.read_text().strip()!=key:
            p=subprocess.run(cmd,cwd=d)
            assert p.returncode in (0,1)
            shutil.copy(d/'result.tsv',path)
            cache.write_text(key+'\n')
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
        return dict(command=cmd,total=len(rows),refused=sum(r['result']=='refused' for r in rows),hash=key)

if __name__=='__main__':
    if Path('extra.lsrk').exists():
        name=sys.argv[1]
        files=['rows','format','escapes','shape','observation',name]
        imports={}
        lines=[]
        for x in files:
            for l in Path(x+'.lsrk').read_text().splitlines():
                if l.startswith('from '):
                    m,s=l.split(' import ')
                    if m!='from "digest.lsrk"' and name=='decode': m='from "base.lsrk"'
                    imports.setdefault(m,[]).append(s)
                else: lines.append(l)
        cases=Path('extra.lsrk').read_text().split('pub fn test_')[1:]
        tests=['pub fn test_'+t for t in (cases[:2] if name=='decode' else cases[2:])]
        Path('test.lsrk').write_text('\n'.join([m+' import '+', '.join(names) for m,names in imports.items()]+lines+tests))
        p=subprocess.run([os.environ['LASER'],'test','test.lsrk','--json'],stdout=subprocess.PIPE)
        if p.returncode: sys.exit(1)
        j=json.loads(p.stdout)
        assert j['ok'] and j['passed']==len(tests) and j['entry_errors']==0
        assert [x['status'] for x in j['entries']]==['complete']
    else:
        for name in sys.argv[1:]: print(check(name),flush=True)
