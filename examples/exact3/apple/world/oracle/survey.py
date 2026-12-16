import csv,os,subprocess,hashlib,json
from pathlib import Path
def fingerprint(f,source):
    # Match the exact dependency and test selection used in fault.py. Include
    # the raw vectors and the explanations for this file's survivors too.
    from fault import declarations,focused
    tests=focused(source,set(declarations(f.read_text())))
    ledger=[line for line in Path('mutation-survivors.tsv').read_bytes().splitlines()
            if line.split(b'\t')[0]==f.name.encode()]
    scripts=[Path('oracle',name+'.py').read_bytes() for name in ('fault','join','graph')]
    parts=[f.read_bytes(),tests.encode(),Path('types.lsrk').read_bytes(),*scripts,
           Path('oracle/vectors.txt').read_bytes(),Path('oracle/answers.txt').read_bytes(),*ledger]
    return hashlib.sha256(b'\0'.join(parts)).hexdigest()

def survey(work):
    from join import join
    from portable import vendored
    vendor=vendored()['sha256']
    def stamp(pin,digest):
        return hashlib.sha256((pin+vendor+digest).encode()).hexdigest()
    source=join()+'\n'+(work/'tests.lsrk').read_text()
    prior=json.loads(Path('evidence.json').read_text())['mutations']
    def table(path):
        with path.open() as f: return list(csv.DictReader(f,delimiter='\t'))
    def key(r): return tuple(r[k] for k in ('file','line','was','became'))
    known={key(r):r['reason'] for r in table(Path('mutation-survivors.tsv'))}
    env=dict(os.environ,AW_ROOT=str(Path.cwd()),AW_SUITE=str(work/'tests.lsrk'))
    root=Path.cwd()
    summary={}
    for f in sorted(Path().glob('*.lsrk')):
        if f.stem=='types':continue
        digest=fingerprint(f,source)
        old=prior.get(f.name,{})
        if (old.get('inputs_sha256')==digest and not old['unresolved']
            and old.get('survey_sha256')==stamp(env['K_PIN'],digest)
            and old['compiler_pin']==env['K_PIN'] and len(env['K_PIN'])==40 and old['seeded']>0
            and old['refused']+old['equivalent']==old['seeded']):
            print('retained survey',f.name,old['compiler_pin'],flush=True)
            summary[f.name]=old
            continue
        tsv=work/(f.stem+'.tsv')
        cmd=['kmutate',f.name,'--root','.','--max','40','--jobs','2','--seed','17',
            '--fast','python3 -B oracle/fault.py '+f.name,
            '--run','python3 -B oracle/fault.py '+f.name+' --full','--out',str(tsv)]
        tsv.unlink(missing_ok=True)
        res=subprocess.run(cmd,cwd=root,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(res.stdout,flush=True)
        assert '0 timed out' in res.stdout and tsv.exists(),f
        rows=table(tsv)
        assert 0<len(rows)<=40 and all(r['result'] in ('SURVIVED','refused') for r in rows)
        for r in rows:
            assert r['file']==f.name and r['source']==f.read_text().splitlines()[int(r['line'])-1].strip()
        survived=[r for r in rows if r['result']=='SURVIVED']
        summary[f.name]=dict(inputs_sha256=digest,survey_sha256=stamp(env['K_PIN'],digest),compiler_pin=os.environ["K_PIN"],command=cmd[:-1]+['$WORK/'+tsv.name],seeded=len(rows),refused=len(rows)-len(survived),
            equivalent=sum(key(r) in known for r in survived),
            unresolved=[r for r in survived if key(r) not in known])
    return summary
