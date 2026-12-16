"""Verify retained evidence. Never convert a failed match to a legacy run."""
import csv
import hashlib
import json
import subprocess
from tool_identity import identity


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def inputs(root, k, data, pins):
    from mutant import select
    # Cover the full join before pruning, all group vendor files, shared
    # records, the actual per-file replay and the code running both stages.
    common = hashlib.sha256(k.encode())
    files = [root.parent/'types.lsrk', *sorted((root/'vendor').rglob('*.lsrk'))]
    files.extend(root/'oracle'/script for script in
                 ('mutant.py', 'sweep.sh', 'wasm.js', 'replay.py', 'deps.py', 'check.py'))
    for path in files:
        common.update(str(path.relative_to(root.parent)).encode())
        common.update(hashlib.sha256(path.read_bytes()).digest())
    result = {}
    for name,pin in pins.items():
        suite,vectors = select(name,k,data)
        h = common.copy()
        for raw in (pin.encode(), (root/(name+'.lsrk')).read_bytes(), suite.encode(), vectors.encode()):
            h.update(hashlib.sha256(raw).digest())
        result[name] = h.hexdigest()
    return result


def read_rows(directory, root, name, size):
    file = name+'.lsrk'
    with (directory/(name+'.tsv')).open() as f:
        rows = list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))
    if len(rows)!=size:
        raise ValueError(f'{name}: expected {size} mutation rows, saw {len(rows)}')
    source = (root/file).read_text().splitlines()
    with (root/'mutation-survivors.tsv').open() as details:
        proofs = list(csv.DictReader(details,delimiter='\t'))
    for row in rows:
        if row['file']!=file or source[int(row['line'])-1].strip()!=row['source']:
            raise ValueError(f'stale mutation site {row}')
        if row['result']=='SURVIVED':
            if not any(p['file']==file and p['line']==row['line'] and p['reason'].strip()
                       and p['change']==row['was']+' to '+row['became'] for p in proofs):
                raise ValueError(f'unexplained survivor {row}')
        elif row['result']!='refused':
            raise ValueError(f'incomplete mutation {row}')
    return sum(row['result']=='refused' for row in rows)


def sample(root, work, rerun, k, data):
    here = root/'oracle'
    names = {path.removesuffix('.lsrk') for path in (root/'sources.txt').read_text().splitlines()
             if '/' not in path}
    pins = json.loads((here/'sweep-pins.json').read_text())
    bound = json.loads((here/'sweep-inputs.json').read_text())
    previous = json.loads((here/'sweep-archive.json').read_text())
    results = json.loads((here/'sweep-results.json').read_text())
    if (set(pins)!=names or set(results)!=names or set(bound) & set(previous)
            or set(bound) | set(previous)!=names
            or not {'control_roles','diagnostics','inherit','retention'} <= set(bound)):
        raise ValueError('incomplete sweep manifest')
    # Never use the earlier eight-fault samples as cache hits. Preserve
    # them with their original pins, source bytes and output digests.
    for name, old in previous.items():
        if pins[name]!=old['pin'] or sha((root/(name+'.lsrk')).read_bytes())!=old['source']:
            raise ValueError(f'{name}: archived source or pin changed, sweep this file')
        if 'program_sha256' in old:
            from mutant import select
            suite,vectors = select(name,k,data)
            if sha((suite+vectors).encode())!=old['program_sha256']:
                raise ValueError(f'{name}: retained replay program changed, sweep this file')
    pin = identity()['pins']['laser']
    current = inputs(root,k,data,{name:pin for name in bound})
    changed = sorted(name for name in bound if pins[name]!=pin or current[name]!=bound[name])
    if changed and not rerun:
        raise ValueError('mutation input hash or compiler mismatch: '+', '.join(changed))
    refused = {}
    counts = {}
    for name in sorted(names):
        directory = here
        if name in changed:
            directory = work
            (work/f'{name}.tsv').unlink(missing_ok=True)
            status = subprocess.run(['bash','oracle/sweep.sh',name],cwd=root).returncode
            if status not in (0,1):
                raise ValueError(f'{name}: kmutate exited {status}')
            pins[name] = pin
            results[name] = sha((work/f'{name}.tsv').read_bytes())
        if results[name]!=sha((directory/f'{name}.tsv').read_bytes()):
            raise ValueError(f'{name}: mutation result hash mismatch')
        counts[name] = 8 if name in previous else 40
        refused[name] = read_rows(directory, root, name, counts[name])
    if changed:
        for kind,values in [('pins',pins),('inputs',current),('results',results)]:
            (work/f'sweep-{kind}.json').write_text(json.dumps(values,indent=2,sort_keys=True)+'\n')
    return dict(input_sha256=current, result_sha256=results, matched=sorted(current),
                archived=sorted(previous), pins=pins, seed=71, per_file=counts, refused=refused,
                rerun=changed, mode='fresh' if changed else 'recorded',
                reproduce='./check.sh sweep',exceptions='mutation-survivors.tsv')
