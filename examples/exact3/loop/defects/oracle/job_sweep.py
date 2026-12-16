"""Use the smaller fixed replay for admission, record and publication faults."""
from pathlib import Path
import tempfile,hashlib,subprocess,csv,sys,shutil,os,json
import more

def check(name):
    with tempfile.TemporaryDirectory() as tmp:
        d=Path(tmp)
        (d/'oracle').mkdir()
        for f in ['oracle/more.py','oracle/replay.py','oracle/more.jsonl','oracle/jobs.lsrk','oracle/job_sweep.py']:
            shutil.copy(f,d/f)
        for f in ['rows','escapes','format','shape','observation','record','step','plan']:
            shutil.copy(f+'.lsrk',d)
        for f in ['../shared/unit_catalog.lsrk','../types.lsrk','vendor/base/text.lsrk']:
            shutil.copy(f,d)
        h=hashlib.sha256(os.environ['K_PIN'].encode())
        for p in sorted(d.rglob('*')):
            if p.is_file(): h.update(p.read_bytes())
        key=h.hexdigest()
        path=Path(f'oracle/{name}.tsv')
        cache=path.with_suffix('.sha256')
        cmd=['kmutate',name+'.lsrk','--root','.','--run','python3 -B oracle/job_sweep.py fault',
             '--max','10','--jobs','2','--timeout','150','--out','result.tsv']
        if not cache.exists() or cache.read_text().strip()!=key:
            p=subprocess.run(cmd,cwd=d)
            assert p.returncode in (0,1)
            shutil.copy(d/'result.tsv',path)
            cache.write_text(key+'\n')
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
        return dict(command=cmd,total=len(rows),refused=sum(r['result']=='refused' for r in rows),hash=key)

if __name__=='__main__':
    if sys.argv[1]=='fault':
        source='\n'.join(Path(f+'.lsrk').read_text() for f in ['plan','rows','escapes','format','shape','observation','step','record'])
        lines=source.splitlines()
        tests=list(more.tests())
        Path('test.lsrk').write_text('\n'.join([l for l in lines if l.startswith('from ')]+[l for l in lines if not l.startswith('from ')]+tests))
        p=subprocess.run([os.environ['LASER'],'test','test.lsrk','--json'],stdout=subprocess.PIPE)
        if p.returncode: sys.exit(1)
        j=json.loads(p.stdout)
        assert j['ok'] and j['passed']==len(tests) and j['entry_errors']==0
        assert [x['status'] for x in j['entries']]==['complete']
    else:
        for name in sys.argv[1:]: print(check(name),flush=True)
