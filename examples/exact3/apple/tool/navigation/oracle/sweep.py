from pathlib import Path
import os,shutil,hashlib,json,subprocess,csv
def sweep(file,source,tests,work,env,refresh):
    # Isolate the smallest complete test stage. No Cargo or oracle
    # recomputation inside the mutation loop.
    home=work/file.replace('.lsrk','')
    home.mkdir()
    (home/file).write_text(source)
    (home/'cases.inc').write_text(tests)
    shutil.copyfile('vendor/base/text.lsrk',home/'text.lsrk')
    cmd='cat '+file+' cases.inc > replay.lsrk && "$LASER" test replay.lsrk --pilot-fuel 200000000 --json'
    if os.getenv('LANE_ROOT'):
        cmd='. "$LANE_ROOT/lane-env.sh" && '+cmd
    args=['kmutate',file,'--root','.','--max','40','--jobs','2','--run',cmd,'--out','results.tsv']
    h=hashlib.sha256()
    for path in sorted(home.iterdir()):
        h.update(path.read_bytes())
    h.update(json.dumps(args).encode())
    h.update(os.environ['K_PIN'].encode())
    data=Path('oracle/mutations')
    data.mkdir(exist_ok=True)
    result=data/(file+'.json')
    if refresh and (not result.exists() or json.loads(result.read_text())['sha256']!=h.hexdigest()):
        print('sweeping',file,flush=True)
        proc=subprocess.run(args,cwd=home,env=env)
        rows=list(csv.DictReader(open(home/'results.tsv'),delimiter='\t'))
        assert rows and all(r['result'] in ['refused','SURVIVED'] for r in rows)
        result.write_text(json.dumps(dict(command=args,sha256=h.hexdigest(),compiler=os.environ['K_PIN'],rows=rows),indent=1)+'\n')
    record=json.loads(result.read_text())
    assert record['sha256']==h.hexdigest(),file+' needs ./check.sh survey'
    rows=record['rows']
    survivors=[r for r in rows if r['result']=='SURVIVED']
    if not refresh:
        reasons=Path('mutation-survivors.tsv').read_text()
        for r in survivors:
            key='\t'.join(r[k] for k in ('file','line','was','became'))
            assert key+'\t' in reasons,key
    return dict(seeded=len(rows),refused=len(rows)-len(survivors),survived=len(survivors),sha256=h.hexdigest())
