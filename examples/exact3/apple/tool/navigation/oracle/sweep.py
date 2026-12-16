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
    # A receipt carries its original environment setup. A reader without
    # that setup can still verify the same sources and tests.
    setup='. "$LANE_ROOT/lane-env.sh" && '
    data=Path('oracle/mutations')
    data.mkdir(exist_ok=True)
    result=data/(file+'.json')
    if not refresh and result.exists():
        previous=json.loads(result.read_text())['command']
        if previous[previous.index('--run')+1].startswith(setup):
            cmd=setup+cmd
    elif os.getenv('LANE_ROOT'):
        cmd=setup+cmd
    args=['kmutate',file,'--root','.','--max','40','--jobs','2','--run',cmd,'--out','results.tsv']
    h=hashlib.sha256()
    for path in sorted(home.iterdir()):
        h.update(path.read_bytes())
    h.update(json.dumps(args).encode())
    h.update(os.environ['K_PIN'].encode())
    if refresh:
        print('sweeping',file,flush=True)
        subprocess.run(args,cwd=home,env=env)
        rows=list(csv.DictReader(open(home/'results.tsv'),delimiter='\t'))
        assert rows and all(r['result'] in ['refused','SURVIVED'] for r in rows)
        result.write_text(json.dumps(dict(command=args,sha256=h.hexdigest(),compiler=os.environ['K_PIN'],rows=rows),indent=1)+'\n')
    record=json.loads(result.read_text())
    assert record['sha256']==h.hexdigest(),file+' needs ./check.sh survey'
    assert record['command']==args and record['compiler']==os.environ['K_PIN']
    rows=record['rows']
    assert len(rows)==40 and all(r['result'] in ('refused','SURVIVED') for r in rows)
    survivors=[r for r in rows if r['result']=='SURVIVED']
    if not refresh:
        reasons=Path('mutation-survivors.tsv').read_text()
        for r in survivors:
            key='\t'.join(r[k] for k in ('file','line','was','became'))
            assert key+'\t' in reasons,key
    return dict(seeded=len(rows),refused=len(rows)-len(survivors),survived=len(survivors),sha256=h.hexdigest())
