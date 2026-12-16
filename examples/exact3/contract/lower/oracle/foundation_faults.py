"""Reuse named refusals only for the same toolchain and exact replay sources."""
from pathlib import Path
import hashlib
import json
import re

from join import parts, src
from replay import replay


def fingerprint(initial):
    files = ['types.lsrk', *('foundation/'+name+'.lsrk' for name in parts),
             *('vendor/base/'+name+'.lsrk' for name in ('fields','text','checksum','radix','cursor')),
             *('oracle/'+name for name in ('join.py','check.py','foundation_faults.py',
                                            'replay.py','replay.lsrk','refusal.lsrk','vectors.tsv'))]
    return dict(**initial, files={f:hashlib.sha256((src/f).read_bytes()).hexdigest() for f in files})


def witness(log, code):
    failed = re.findall(r'^\s*FAIL (test_cl_\w+):',log,re.M)
    summary = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed',log)
    if not failed or not summary or int(summary[2])-int(summary[1]) != len(failed):
        raise ValueError(f'expected named test failures on all arms: {log[-500:]}')
    if any('pub fn '+name+'(' not in code for name in failed):
        raise ValueError('failure outside the generated replay')
    return dict(test=failed[0], log_sha256=hashlib.sha256(log.encode()).hexdigest())


def check_faults(work, initial, source, mutations, parity):
    manifest = src/'oracle/foundation-refusals.json'
    inputs = fingerprint(initial)
    prior = json.loads(manifest.read_text()) if manifest.is_file() else {}
    saved = prior['refused'] if prior.get('inputs') == inputs else {}
    refused = {}
    reused = 0
    for i,(tag,old,new) in enumerate(mutations):
        if source.count(old)!=1 or old==new:
            raise ValueError(f'invalid mutation {i}: {old!r}')
        code = source.replace(old,new)+replay([tag])
        digest = hashlib.sha256(code.encode()).hexdigest()
        if digest in refused:
            raise ValueError(f'duplicate mutation {i}')
        if digest in saved:
            row = saved[digest]
            if not (re.fullmatch(r'[0-9a-f]{64}',row['log_sha256'])
                    and re.fullmatch(r'test_cl_\w+',row['test'])
                    and 'pub fn '+row['test']+'(' in code):
                raise ValueError(f'invalid named refusal for mutation {i}')
            refused[digest] = row
            reused += 1
        else:
            result = parity(code,'mut'+str(i),False)
            if not result.returncode:
                raise ValueError(f'mutation {old} not refused by replay')
            refused[digest] = witness(result.stdout,code)
    if fingerprint(initial) != inputs:
        raise ValueError('foundation inputs changed during replay')
    receipt = json.dumps(dict(inputs=inputs,refused=refused),indent=2)+'\n'
    (work/manifest.name).write_text(receipt)
    print(len(refused),'mutations refused,',reused,'verified from exact inputs',flush=True)
    return dict(reused=reused, fresh=len(refused)-reused,
                manifest_sha256=hashlib.sha256(receipt.encode()).hexdigest())
