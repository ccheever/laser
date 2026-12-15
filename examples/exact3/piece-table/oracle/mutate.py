from pathlib import Path
import os,sys,subprocess,json
s=Path(sys.argv[1])
src=(s/'replay.lsrk').read_text()
rows=[]
for line in Path('oracle/mutations.tsv').read_text().splitlines():
    name,old,new,*which=line.split('\t')
    test=src
    if which:
        v=(s/'vectors').read_text().splitlines()[int(which[0])]
        test=src.split('pub fn test_dg_vector_')[0]+f'pub fn test_dg_vector() -> bool:\n\tfacets no_gc, fuel\n\treturn {v}\n'
    if old not in test:raise ValueError(name+' absent')
    path=s/'mutant.lsrk'
    path.write_text(test.replace(old,new,1))
    proc=subprocess.run([os.environ['LASER'],'test',path,'--json'],capture_output=True,text=True)
    try:
        data=json.loads(proc.stdout)
        ok=proc.returncode!=0 and data['failed']>0 and not data['ok']
    except Exception:ok=False
    print(name,proc.stdout[:250],proc.stderr[:180],flush=True)
    rows.append(dict(name=name,refused=ok))
(s/'mutations.json').write_text(json.dumps(rows))
if not all(row['refused'] for row in rows):sys.exit(1)
