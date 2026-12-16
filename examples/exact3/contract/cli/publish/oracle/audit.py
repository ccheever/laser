import csv,os,shlex,subprocess,json,hashlib
from pathlib import Path
from join import sources

def audit(root,work,results,clean,names=None):
    allowed = {(r['file'],r['line'],r['was'],r['became']):r['reason'] for r in
               csv.DictReader((root/'mutation-survivors.tsv').open(),delimiter='\t')}
    audit_env = os.environ.copy()
    audit_env['CARGO_TARGET_DIR'] = str(work.parent)
    audit_env['PUBLISH_SHARED']=str(root.parent/'shared')
    prior=json.loads((root/'oracle/prior_mutations.json').read_text())
    if names is None:
        names=['publish_store']
        for module in [*sources,"publish_seams"]:
            unchanged=module!='publish_seams' or hashlib.sha256((root/'oracle/seam_cases.lsrk').read_bytes()).hexdigest()==prior[module]['test_sha256']
            if unchanged and hashlib.sha256((root/(module+'.lsrk')).read_bytes()).hexdigest()==prior[module]['sha256']:
                results.setdefault('retained_mutations',[]).append(prior[module])
            else:
                names.append(module)
    for module in names:
        dest=work/(module+'.tsv')
        dest.unlink(missing_ok=True)
        command='if [ -n "$PUBLISH_SHELL_INIT" ]; then . "$PUBLISH_SHELL_INIT"; fi; python3 oracle/mutant.py'
        if module=='publish_seams': command=command.replace('mutant.py','seams.py')
        if module=='publish_store': command=command.replace('mutant.py','store.py')
        if module=='scan': command+=' scan'
        args=['kmutate',module+'.lsrk','--root','.','--run',command,'--jobs','2','--out',str(dest)]
        print('mutating',module,flush=True)
        p=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,cwd=root,env=audit_env)
        (work/(module+'.audit.log')).write_text(p.stdout)
        record=dict(name='audit_'+module,command=clean(shlex.join(args)),exit=p.returncode,cwd='$GROUP')
        results['rungs']['2'].append(record)
        rows=list(csv.DictReader(dest.open(),delimiter='\t')) if dest.exists() else []
        record.update(seeded=len(rows),refused=sum(r['result']=='refused' for r in rows))
        record['survivors']=[{k:r[k] for k in ('line','was','became','result','source')} for r in rows if r['result']!='refused']
        for row in record['survivors']:
            key=(module+'.lsrk',row['line'],row['was'],row['became'])
            if key in allowed and row['result']=='SURVIVED':
                row['equivalent']=allowed[key]
        if not rows or p.returncode not in (0,1) or any('equivalent' not in row for row in record['survivors']):
            record['output']=clean(p.stdout[-2800:])
            results['failed_steps'].append(record['name'])
        print(p.stdout[:850])
