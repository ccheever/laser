"""Group checks for the paged ABI and content-addressed mutation evidence."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil

from inputs import cli, digest, snapshot
from pages import generate

here = Path(__file__).resolve().parent
records = here/'samples.json'
modules = ('cap','diff','excerpt','wide')


def stage(work,module):
    directory = work/('audit-'+module)
    directory.mkdir(exist_ok=True)
    pending = [module+'_test.lsrk',module+'.lsrk']
    files = {}
    while pending:
        name = pending.pop()
        if name in files:
            continue
        data = (work/name).read_bytes()
        (directory/name).write_bytes(data)
        files[name] = hashlib.sha256(data).hexdigest()
        pending.extend(re.findall(r'(?m)^from "([^"]+)" import ',data.decode()))
    # Keep a subset of the same Rust vectors for the cheap first refusal.
    text = (directory/(module+'_test.lsrk')).read_text()
    parts = re.split(r'(?m)(?=^pub fn test_cli_)',text)
    fast = parts[:1]+[p for i,p in enumerate(parts[1:]) if i<10 or i%5==0 or
                       'window' in p or re.search(r'_(?:17[4-9]|18[0-3])\(',p)]
    (directory/'fast.lsrk').write_text(''.join(fast))
    files['fast.lsrk'] = hashlib.sha256((directory/'fast.lsrk').read_bytes()).hexdigest()
    return directory,files


def key(files,evidence):
    # Generated replay files contain the complete vectors and private checks.
    return digest([files,evidence['compiler_pin'],evidence['exact3_pin'],
                   evidence['vendor_base']['sha256']])


def sample(work,module,run,evidence,failures):
    directory,files = stage(work,module)
    replay = key(files,evidence)
    name = 'audit_'+module
    path = work/(module+'-sample.json')
    tool = hashlib.sha256(Path(shutil.which('kmutate')).read_bytes()).hexdigest()
    prefix = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec "$LASER" test '
    command = ['kmutate',module+'.lsrk','--root','.', '--jobs','2','--max','40','--seed','1',
               '--timeout','180','--out','../'+module+'-audit.tsv',
               '--fast',prefix+'fast.lsrk --pilot-fuel 200000000',
               '--run',prefix+module+'_test.lsrk --pilot-fuel 200000000']
    signature = digest([replay,tool,command])
    saved = json.loads(records.read_text()).get(module,{}) if records.exists() else {}
    if path.exists():
        local = json.loads(path.read_text())
        if local.get('signature')==signature:
            saved = local
    if (not os.getenv('CLI_FRESH_MUTATIONS') and saved.get('replay')==replay
            and saved['step']['audit_pin']==evidence['compiler_pin']
            and (saved.get('signature')==signature or saved.get('prior_commit'))):
        entry = dict(saved['step'],reused=True)
        evidence['rungs']['2'].append(entry)
        print(name,'reusing',entry['audit_pin'],flush=True)
    else:
        table = work/(module+'-audit.tsv')
        table.unlink(missing_ok=True)
        run(2,name,command,cwd=directory,audit=True)
        entry = evidence['rungs']['2'][-1]
        with table.open() as stream:
            rows = list(csv.DictReader(stream,delimiter='\t'))
        entry.update(audit_pin=evidence['compiler_pin'],sample_sha256=signature,
                     seeded=len(rows),refused_count=sum(r['result']=='refused' for r in rows),
                     timeouts=[r for r in rows if r['result']=='timeout'],
                     survivors=[r for r in rows if r['result']=='SURVIVED'])
        saved = dict(replay=replay,signature=signature,files=files,step=entry)
    entry['closure_sha256'] = replay
    if (entry['exit'] not in (0,1) or entry['seeded']!=40 or entry['timeouts']
            or entry['refused_count']+len(entry['survivors'])!=entry['seeded']):
        failures.append(name+' incomplete')
    else:
        path.write_text(json.dumps(saved,indent=2)+'\n')
    print(name,entry['refused_count'],'refused,',len(entry['survivors']),'survived',flush=True)
    return {(r['file'],r['line'],r['was'],r['became']) for r in entry['survivors']}


def audit_render(work,oracle,run,evidence,failures):
    evidence['vendor_base'] = snapshot()
    sweep = next(s for s in evidence['rungs']['2'] if s['name']=='sweep')
    log = (work/'sweep.log').read_text()
    boundary = re.search(r'^page boundary comparisons (\d+)$',log,re.M)
    if not boundary or not int(boundary[1]) or not sweep.get('per_entry'):
        failures.append('missing page comparisons')
        return
    sweep.update(paged_per_entry=sweep['per_entry'],boundary_cases=int(boundary[1]))
    n = generate(work,oracle/'vectors.tsv')
    laser = os.environ['LASER']
    run(2,'replay_wide',[laser,'test','wide_test.lsrk','--pilot-fuel','200000000'])
    step = evidence['rungs']['2'][-1]
    step['vectors'] = n
    count = (work/'wide_test.lsrk').read_text().count('pub fn test_cli_')
    if step.get('passed')!=count:
        failures.append('incomplete paged replay')
        return
    names = re.findall(r'^pub fn (test_\w+)\(', (work/'wide_test.lsrk').read_text(),re.M)
    exports = [a for name in names for a in ('--wasm-export','laser_'+name)]
    run(1,'pages_build',[laser,'build','wide_test.lsrk','--release','--lean',
                         '--target=wasm32',*exports,'-o','pages.wasm'])
    text = run(2,'pages_wasm',['node',oracle.parent/'shared/oracle/wasm.js','pages.wasm',*names])
    if text.splitlines()!=names:
        failures.append('incomplete paged Wasm replay')
    evidence['rungs']['2'][-1].update(passed=len(text.splitlines()),target='wasm32')
    expected = set()
    for table in (cli/'mutation-survivors.tsv',here.parent/'mutation-survivors.tsv'):
        with table.open() as stream:
            for row in csv.DictReader(stream,delimiter='\t'):
                if row.get('source','kmutate')=='kmutate' and row['reason'] and row['file'] in {m+'.lsrk' for m in modules}:
                    expected.add(tuple(row[k] for k in ('file','line','was','became')))
    seen = set()
    for module in modules:
        seen.update(sample(work,module,run,evidence,failures))
    for item in sorted(seen-expected):
        failures.append('unexplained survivor '+str(item))
    for item in sorted(expected-seen):
        failures.append('stale survivor '+str(item))
