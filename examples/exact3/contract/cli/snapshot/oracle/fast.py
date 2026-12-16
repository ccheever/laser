"""Run fixed predicates first. Only accepted mutants need the three builds."""
import csv, hashlib, json, os, re, shlex, shutil
from group_runner import clean, evidence, failures, oracle, repo, run, work
from audit_gate import before_audit
import samples

def sweep(module):
    before_audit()
    name='audit_'+module
    directory=work/'audit'
    directory.mkdir(exist_ok=True)
    path=work/(module+'-audit.tsv')
    log=work/(name+'.log')
    meta=path.with_suffix('.json')
    program=(work/(module+'_test.lsrk')).read_text()
    names=re.findall(r'^pub fn (test_cli_\w+)\(\) -> bool:',program,re.M)
    assert names and len(names)==len(set(names))
    quick=program+'\npub fn cli_snapshot_fast() -> u32:\n'
    quick+=''.join(f'\tif not {n}(): return 1\n' for n in names)+'\treturn 0\n'
    script=hashlib.sha256(quick.encode()).hexdigest()
    env='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    fast=env+'result=$("$LASER" run quick_'+module+'.lsrk --entry cli_snapshot_fast) && [ "$result" = 0 ]'
    test=env+'exec "$LASER" test '+module+'_test.lsrk'
    args=['kmutate',module+'.lsrk','--root','.', '--jobs','2','--max','40','--seed','1',
          '--timeout','180','--out',path,'--fast',fast,'--run',test]
    command=clean(shlex.join(map(str,args)))
    prior=json.loads(meta.read_text()) if meta.exists() else {}
    old=prior.get('command','')
    valid=(old and path.exists() and log.exists() and not os.getenv('CLI_FRESH_MUTATIONS')
           and prior['exact3_pin']==evidence['exact3_pin']
           and prior['inputs']==samples.inputs(module,work,oracle,old)
           and prior['log']==samples.digest(log) and prior['table']==samples.digest(path)
           and ('--fast' not in old or (old==command and prior.get('quick')==script)))
    if valid:
        print(name,'reusing',prior['compiler_pin'],flush=True)
        step=dict(name=name,cwd=clean(str(directory)),command=old,exit=prior['exit'],
                  audit_pin=prior['compiler_pin'],reused=True,inputs_sha256=prior['inputs'])
        if '--fast' in old: step['fast_sha256']=script
        evidence['rungs']['2'].append(step)
        output=log.read_text()
    else:
        for p in work.glob('*.lsrk'):
            shutil.copyfile(p,directory/p.name)
        (directory/('quick_'+module+'.lsrk')).write_text(quick)
        path.unlink(missing_ok=True)
        output=run(2,name,args,cwd=directory,exits=(0,1))
        step=evidence['rungs']['2'][-1]
        step.update(audit_pin=evidence['compiler_pin'],fast_sha256=script,
                    inputs_sha256=samples.inputs(module,directory,oracle,command))
    match=re.search(r'(\d+) possible faults, trying (\d+)',output)
    assert match and int(match[2])==min(40,int(match[1]))>0,output[-600:]
    with path.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==int(match[2])
    live=[r for r in rows if r['result']=='SURVIVED']
    refused=sum(r['result']=='refused' for r in rows)
    step.update(possible=int(match[1]),seeded=len(rows),refused=refused,survivors=live,
                timeouts=[r for r in rows if r['result']=='timeout'])
    with (repo/'mutation-survivors.tsv').open() as f:
        expected={tuple(r[:4]) for r in list(csv.reader(f,delimiter='\t'))[1:] if r[0]==module+'.lsrk' and r[4]}
    got={(r['file'],r['line'],r['was'],r['became']) for r in live}
    if refused+len(live)!=len(rows) or got!=expected:
        failures.append(name)
    if not valid and refused+len(live)==len(rows):
        samples.retain(path,step,evidence)
        info=json.loads(meta.read_text())
        info.update(command=command,quick=script)
        meta.write_text(json.dumps(info))
