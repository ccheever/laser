"""Reuse a sample only for the same compiler and complete import closure."""
import json
from group_runner import audit, evidence, work


def checked_sample(module):
    meta = work/(module+'-audit.json')
    if meta.exists():
        prior = json.loads(meta.read_text())
        if prior.get('compiler_pin') != evidence['compiler_pin']:
            meta.unlink()
    # The common runner also supports replay-only reuse across builds.
    # Require its stronger full-input hash in this group.
    if meta.exists():
        prior.pop('replay', None)
        meta.write_text(json.dumps(prior))
    audit(module)


def section_sample(module):
    import csv
    import hashlib
    import re
    import shlex
    import shutil
    from group_runner import run, clean, oracle, repo, failures
    from audit_gate import before_audit
    from samples import inputs, digest, retain
    before_audit()
    directory = work/('sweep-'+module)
    directory.mkdir(exist_ok=True)
    files = [module+'.lsrk',module+'_test.lsrk',module+'_pin.in',module+'_oracle.rs']
    if module=='redact':
        files.append('text.lsrk')
    elif module != 'media':
        files.append('media.lsrk')
    if module=='bindings':
        files.extend(['data.lsrk','text.lsrk'])
    for name in files:
        shutil.copyfile(work/name, directory/name)
    source = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    test = '"$LASER" test '+module+'_test.lsrk'
    slow = (test+' && "$LASER" build '+module+'.lsrk --release --lean --static-lib lib'+
            module+'.a --emit-abi abi && rustc --edition=2024 '+module+
            '_oracle.rs -L native=. -l static='+module+' -o probe && ./probe 4096')
    name = 'audit_'+module
    path = work/(module+'-audit.tsv')
    cache = path.with_suffix('.json')
    log = work/(name+'.log')
    cmd = ['kmutate', module+'.lsrk', '--root','.', '--jobs','2','--max','40','--seed','1',
           '--timeout','180','--out',path,'--fast',source+test,'--run',source+slow]
    command = clean(shlex.join(map(str,cmd)))
    key = hashlib.sha256((inputs(module,directory,oracle,command) +
        digest(directory/(module+'_pin.in'))+digest(directory/(module+'_oracle.rs'))+
        evidence['compiler_pin']+evidence['rustc']).encode()).hexdigest()
    prior = json.loads(cache.read_text()) if cache.exists() else {}
    if (prior.get('inputs')==key and prior['compiler_pin']==evidence['compiler_pin']
        and prior['exact3_pin']==evidence['exact3_pin'] and path.exists() and log.exists()
        and prior['table']==digest(path) and prior['log']==digest(log)):
        entry = dict(name=name, command=command, cwd=clean(str(directory)), exit=prior['exit'], reused=True)
        evidence['rungs']['2'].append(entry)
        out = log.read_text()
        print(name, 'reusing sample',key)
    else:
        path.unlink(missing_ok=True)
        out = run(2,name,cmd,cwd=directory,exits=(0,1))
        entry = evidence['rungs']['2'][-1]
    match = re.search(r'(\d+) possible faults, trying (\d+)',out)
    assert match and int(match[2])==min(40,int(match[1])) and int(match[2])>0
    rows = list(csv.DictReader(path.open(),delimiter='\t'))
    refused = sum(row['result']=='refused' for row in rows)
    surviving = [row for row in rows if row['result']=='SURVIVED']
    entry.update(inputs_sha256=key, audit_pin=evidence['compiler_pin'],possible=int(match[1]),
        seeded=len(rows),refused=refused,survivors=surviving,
        timeouts=[row for row in rows if row['result']=='timeout'])
    seen = {(r['file'],r['line'],r['was'],r['became']) for r in surviving}
    with (repo/'mutation-survivors.tsv').open() as f:
        known = {tuple(r[:4]) for r in list(csv.reader(f,delimiter='\t'))[1:]
                 if r[0]==module+'.lsrk' and r[4]}
    print(out)
    if seen!=known or refused+len(surviving)!=len(rows) or len(rows)!=int(match[2]):
        failures.append(name)
    if len(rows)==int(match[2]) and refused+len(surviving)==len(rows):
        retain(path,entry,evidence)
