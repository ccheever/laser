"""Pin retained samples to their compiler, checked source, replay and vendors."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import shlex
from group_runner import run, work, evidence, failures, repo, oracle

def digest(data):
    return hashlib.sha256(data).hexdigest()

def checksum(module, files, rows):
    pin=evidence['compiler_pin']
    inputs=dict(compiler_pin=pin,exact3_pin=evidence['exact3_pin'],
                inputs={str(k):digest(v.read_bytes()) for k,v in sorted(files.items())},
                results=digest(json.dumps(rows,sort_keys=True).encode()))
    if 'messages.lsrk' in files:
        # Keep the originating files as well as the actual staged closures.
        vendor=repo.parent/'vendor'
        raw=[*sorted((vendor/'grants').glob('*.lsrk')), vendor/'forma/core/grammar.lsrk',
             vendor/'forma/transactions/debug.lsrk',vendor/'contract/syntax/tree/spelling.lsrk',
             vendor/'plan/writer.lsrk',*sorted((repo/'vendor/plan/texts').glob('*.lsrk'))]
        inputs['sources']={str(p.relative_to(repo.parent)):digest(p.read_bytes()) for p in raw}
    inputs['sha256']=digest(json.dumps(inputs,sort_keys=True).encode())
    return inputs

def setup(module):
    paths={}
    def add(path, key=None):
        paths[key or path.name]=path
    def add_imports(path):
        if path.name in paths: return
        add(path)
        for name in re.findall(r'(?m)^from "([^"]+)" import ',path.read_text()):
            add_imports(work/name)
    add_imports(work/(module+'.lsrk'))
    add(oracle/'fast.py')
    add(repo.parent/'shared/oracle/wasm.js')
    if module in ('publication','expression','directory','grant_text'):
        add(work/(module+'_test.lsrk'))
        if module=='grant_text':add(oracle/'grant_text.tsv')
    else:
        add(work/'order')
        add(work/'native.py')
        add(work/'compare.rs')
        add(work/'frames')
        add(oracle/'entries/entries.tsv')
        for sibling in (work/'order').read_text().split():
            path=work/(sibling+'.lsrk')
            # Other private siblings have independent samples. Include
            # every shared or vendored import of the actual linked source.
            if sibling in ('messages','schema_data'):add(path)
            for name in re.findall(r'(?m)^from "([^"]+)" import ',path.read_text()):
                add_imports(work/name)
        if module=='strings':
            for n in ('table_test.lsrk','strings_fast.py'):add(oracle/n)
        else:
            add(oracle/'entry_fast.py')
            add(work/'entries_test.lsrk')
    return paths

def read_rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def compact(rows):
    return [{k:r[k] for k in ('file','line','class','was','became','result','seconds')} for r in rows]

def commands(module):
    prefix='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec '
    if module=='strings':
        return [prefix+'python3 strings_fast.py '+arg for arg in ('fast','full')]
    if module in ('publication','expression','directory','grant_text'):
        return [prefix+'python3 fast.py '+module, prefix+'"$LASER" test '+module+'_test.lsrk --native-timeout-ms 3600000']
    return [prefix+'python3 entry_fast.py '+module, prefix+'python3 native.py']

def audit_module(module):
    key=module+'.lsrk'
    records=read_rows(repo/'mutation-sample.tsv')
    rows=[r for r in records if r['file']==key]
    files=setup(module)
    locks=json.loads((repo/'mutation-lock.json').read_text())
    lock=locks.get(module,{})
    current=checksum(module,files,rows)
    name='audit_'+module if module=='grant_text' else 'sample_'+module
    if lock.get('sha256')==current['sha256'] and not os.getenv('CLI_FRESH_MUTATIONS'):
        step=dict(name=name,audit_pin=lock['compiler_pin'],inputs_sha256=lock['sha256'],
                  command=lock['command'],exit=lock['exit'],reused=True,cwd=lock['cwd'])
        evidence['rungs']['2'].append(step)
        print('retained',module,lock['compiler_pin'])
    else:
        folder=work/('faults-'+module)
        folder.mkdir(exist_ok=True)
        for filename,path in files.items():
            shutil.copyfile(path,folder/filename)
        for p in (oracle/'fast.py',repo.parent/'shared/oracle/wasm.js'):
            shutil.copyfile(p,folder/p.name)
        if module not in ('publication','expression','directory','grant_text'):
            for sibling in (work/'order').read_text().split():
                shutil.copyfile(work/(sibling+'.lsrk'),folder/(sibling+'.lsrk'))
            for p in (oracle/'entry_fast.py',work/'entries_test.lsrk'):
                shutil.copyfile(p,folder/p.name)
        fast,full=commands(module)
        dest=work/(module+'-sample.tsv')
        args=['kmutate',key,'--root','.', '--max','40','--jobs','2','--fast',fast,
              '--seed','1','--timeout','240','--out',dest,'--run',full]
        output=run(2,name,args,cwd=folder,exits=(0,1))
        step=evidence['rungs']['2'][-1]
        rows=compact(read_rows(dest))
        current=checksum(module,files,rows)
        step.update(audit_pin=current['compiler_pin'],inputs_sha256=current['sha256'])
        count=re.search(r'(\d+) possible faults, trying (\d+)',output)
        assert count and 0<len(rows)==int(count[2])==min(40,int(count[1]))
        step.update(possible=int(count[1]))
        if os.getenv('RECORD_MANIFEST')=='1':
            locks[module]={**current,**{k:step[k] for k in ('command','exit','cwd')}}
            (repo/'mutation-lock.json').write_text(json.dumps(locks,indent=2,sort_keys=True)+'\n')
            with (repo/'mutation-sample.tsv').open('w') as stream:
                writer=csv.DictWriter(stream,fieldnames=rows[0].keys(),delimiter='\t',lineterminator='\n')
                writer.writeheader()
                writer.writerows([r for r in records if r['file']!=key]+rows)
    survivors=[r for r in rows if r['result']=='SURVIVED']
    refused=sum(r['result']=='refused' for r in rows)
    step.update(seeded=len(rows),refused=refused,survivors=survivors)
    known=read_rows(repo/'mutation-survivors.tsv')
    def item(r):return r['line'],r['was'],r['became']
    if (not rows or len(survivors)+refused!=len(rows) or
        {item(r) for r in known if r['file']==key and r['reason']}!={item(r) for r in survivors}):
        failures.append(name)
