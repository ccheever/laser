"""Reuse a sweep only while every replay input and the compiler match."""
import csv,os,shlex,subprocess,json,hashlib,shutil
from pathlib import Path
from join import sources

shared_inputs={
    'publish_store':['shared/oracle/stage_publish.py','shared/artifacts.lsrk','shared/publication_slots.lsrk',
                     'shared/transaction.lsrk','publish/json_view.lsrk','publish/publication.lsrk'],
    'publish_seams':['shared.lsrk','shared/declarations.lsrk','shared/diagnostics.lsrk',
                     'shared/source_map.lsrk','shared/source_table.lsrk'],
}

def stage_shared(root,work,force=False):
    # The lead's staging scripts use hard links. For a target directory
    # on a different device, give them a byte-identical local source.
    cli=root.parent
    if force or cli.stat().st_dev!=work.stat().st_dev:
        dest=work/'shared-inputs'
        for paths in shared_inputs.values():
            for path in paths:
                target=dest/path
                target.parent.mkdir(exist_ok=True,parents=True)
                target.unlink(missing_ok=True)
                shutil.copyfile(cli/path,target)
        cli=dest
    os.environ['PUBLISH_SHARED']=str(cli/'shared')

def inputs(root,module):
    if module in sources:
        paths=[root/(name+'.lsrk') for name in sources]+list((root/'vendor').rglob('*.lsrk'))
        paths+=[root/'oracle'/name for name in ('check.py','mutant.py','join.py','decisions.py','fixtures.py',
                                                 'protocol.lsrk','vectors.jsonl')]
        extra=root/'oracle'/(module+'_cases.lsrk')
        if extra.exists(): paths.extend([extra,root/'oracle/extra.py'])
    elif module=='plan_edit':
        paths=[root/'plan_edit.lsrk',root/'oracle/edits.py',root/'oracle/edit_cases.lsrk',root/'oracle/edit_limits.lsrk']
        paths.extend(root.parent/'vendor/plan/shared'/name for name in ('plan.lsrk','records.lsrk','tables.lsrk'))
    else:
        paths=[root.parent/name for name in shared_inputs[module]]
        script,tests=('seams','seam') if module=='publish_seams' else ('store','store')
        paths.extend([root/(module+'.lsrk'),root/'oracle'/(script+'.py'),root/'oracle'/(tests+'_cases.lsrk')])
    return {os.path.relpath(p,root):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}

def audit(root,work,results,clean):
    # A concurrent verification sharing the same build directory can
    # reuse the finished sweep instead of issuing duplicate work.
    import fcntl
    with (work/'mutations.lock').open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        verify(root,work,results,clean)

def verify(root,work,results,clean):
    allowed = {(r['file'],r['line'],r['was'],r['became']):r['reason'] for r in
               csv.DictReader((root/'mutation-survivors.tsv').open(),delimiter='\t')}
    audit_env = os.environ.copy()
    audit_env['CARGO_TARGET_DIR'] = str(work.parent)
    audit_env['PUBLISH_PLAN']=str(root.parent/'vendor/plan/shared')
    cache=root/'oracle/prior_mutations.json'
    prior=json.loads(cache.read_text())
    for module in [*sources,*shared_inputs,'plan_edit']:
        hashes=inputs(root,module)
        saved=prior.get(module,{})
        def accepted(record):
            return (record.get('seeded')==40 and record['exit'] in (0,1)
                    and record['refused']+len(record['survivors'])==40
                    and all(r['result']=='SURVIVED' and r.get('equivalent')
                            and r['equivalent']==allowed.get((module+'.lsrk',r['line'],r['was'],r['became']))
                            for r in record['survivors']))
        if (saved.get('compiler_pin')==results['compiler_pin'] and saved.get('inputs')==hashes
            and accepted(saved)):
            results.setdefault('retained_mutations',[]).append(saved)
            continue
        dest=work/(module+'.tsv')
        dest.unlink(missing_ok=True)
        script={'plan_edit':'edits','publish_seams':'seams','publish_store':'store'}.get(module,'mutant')
        command='if [ -n "$PUBLISH_SHELL_INIT" ]; then . "$PUBLISH_SHELL_INIT"; fi; python3 oracle/'+script+'.py'
        if module in sources and (root/'oracle'/(module+'_cases.lsrk')).exists():
            command=command.replace('mutant.py','extra.py '+module)
        fast=command+' '+module if module in sources or module=='plan_edit' else command
        args=['kmutate',module+'.lsrk','--root','.','--fast',fast,'--run',command,
              '--max','40','--jobs','2','--out',str(dest)]
        print('mutating',module,flush=True)
        p=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,cwd=root,env=audit_env)
        (work/(module+'.audit.log')).write_text(p.stdout)
        record=dict(name='audit_'+module,command=clean(shlex.join(args)),exit=p.returncode,cwd='$GROUP',
                    inputs=hashes,compiler_pin=results['compiler_pin'])
        results['rungs']['2'].append(record)
        rows=list(csv.DictReader(dest.open(),delimiter='\t')) if dest.exists() else []
        record.update(seeded=len(rows),refused=sum(r['result']=='refused' for r in rows))
        record['survivors']=[{k:r[k] for k in ('line','was','became','result','source')} for r in rows if r['result']!='refused']
        for row in record['survivors']:
            key=(module+'.lsrk',row['line'],row['was'],row['became'])
            if key in allowed and row['result']=='SURVIVED':
                row['equivalent']=allowed[key]
        if not accepted(record) or inputs(root,module)!=hashes:
            record['output']=clean(p.stdout[-2800:])
            results['failed_steps'].append(record['name'])
        else:
            prior[module]=record
            cache.write_text(json.dumps(prior,indent=2)+'\n')
        print(p.stdout[:850])
