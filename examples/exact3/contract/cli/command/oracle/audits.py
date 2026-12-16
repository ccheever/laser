"""Pin the entire staged import closure and toolchain before reuse."""
import json

from group_runner import work, audit, evidence, oracle
import samples


def sweep(module):
    audit_cache = work/(module+'-audit.json')
    if audit_cache.is_file():
        saved = json.loads(audit_cache.read_text())
        key = samples.inputs(module,work,oracle,
                             saved.get('command',''))
        if saved['compiler_pin']!=evidence['compiler_pin'] or saved['inputs']!=key:
            audit_cache.unlink()
    audit(module)
    step = evidence['rungs']['2'][-1]
    if audit_cache.is_file() and not step.get('reused'):
        saved = json.loads(audit_cache.read_text())
        saved['command'] = step['command']
        audit_cache.write_text(json.dumps(saved))


def accelerated(module):
    import csv, hashlib, shlex, shutil, re
    from group_runner import run, clean, repo, failures
    from audit_gate import before_audit
    before_audit()
    directory=work/('audit_'+module)
    directory.mkdir(exist_ok=True)
    for path in [*work.glob('*.lsrk'),oracle/'fast.py',repo.parent/'shared/oracle/wasm.js']:
        shutil.copy(path,directory)
    out=work/(module+'-audit.tsv')
    cache=work/(module+'-audit.json')
    preamble='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec '
    full=preamble+'"$LASER" test '+module+'_test.lsrk'
    fast=preamble+'python3 fast.py '+module
    cmd=['kmutate',module+'.lsrk','--root','.', '--jobs','2','--seed','1','--max','40',
         '--timeout','300','--out',out,'--fast',fast,'--run',full]
    command=clean(shlex.join(map(str,cmd)))
    assets=[samples.digest(directory/p) for p in ('fast.py','wasm.js')]
    key=samples.inputs(module,directory,oracle,command)
    combined=[key,*assets,evidence['compiler_pin'],evidence['exact3_pin']]
    digest=hashlib.sha256(json.dumps(combined).encode()).hexdigest()
    name='audit_'+module
    saved=json.loads(cache.read_text()) if cache.exists() else []
    if out.exists() and saved[:2]==[digest,samples.digest(out)]:
        entry=dict(name=name,command=command,exit=saved[2] if len(saved)>2 else 0,cwd=clean(str(directory)),reused=True)
        evidence['rungs']['2'].append(entry)
        print(name,'verified retained sample')
    else:
        out.unlink(missing_ok=True)
        result=run(2,name,cmd,cwd=directory,exits=(0,1))
        entry=evidence['rungs']['2'][-1]
        if not out.exists():
            raise RuntimeError(clean(result[-500:]))
    with out.open() as stream:
        rows=list(csv.DictReader(stream,delimiter='\t'))
    survivors=[r for r in rows if r['result']=='SURVIVED']
    refused=sum(r['result']=='refused' for r in rows)
    entry.update(inputs_sha256=digest,seeded=len(rows),refused=refused,survivors=survivors,
                 timeouts=sum(r['result']=='timeout' for r in rows))
    with (repo/'mutation-survivors.tsv').open() as stream:
        known={tuple(r[:4]) for r in list(csv.reader(stream,delimiter='\t'))[1:]
               if r[0]==module+'.lsrk' and r[4]}
    log=(work/(name+'.log')).read_text()
    possible=int(re.search(r'(\d+) possible faults',log)[1])
    assert possible>0
    entry['possible']=possible
    if len(rows)!=min(40,possible) or refused+len(survivors)!=len(rows) or known!={(r['file'],r['line'],r['was'],r['became']) for r in survivors}:
        failures.append(name)
    if len(rows)==min(40,possible) and refused+len(survivors)==len(rows):
        cache.write_text(json.dumps([digest,samples.digest(out),entry['exit']]))
