"""Retain completed kmutate samples in scratch across compiler changes."""
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil


def inputs(module, directory, oracle, command):
    # Include the actual replay program and every imported K dependency.
    # Generated K already embeds the vectors. Also hash the Rust transcripts
    # so a change to an input omitted by the generator invalidates reuse.
    pending = [module+'.lsrk', module+'_test.lsrk']
    files = {}
    while pending:
        name = pending.pop()
        if name in files:
            continue
        data = (directory/name).read_bytes()
        files[name] = hashlib.sha256(data).hexdigest()
        pending.extend(re.findall(r'^\s*from "([^"]+)" import ', data.decode(), re.M))
    for path in sorted(oracle.glob('*.tsv')):
        files[path.name] = digest(path)
    files['command'] = command
    files['kmutate'] = digest(Path(shutil.which('kmutate')))
    return hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def sample(module, directory, oracle, run, evidence, clean, **options):
    work = directory.parent
    name = 'audit_'+module
    path = work/(module+'-audit.tsv')
    log = work/(name+'.log')
    cache = path.with_suffix('.json')
    test = ('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
            'exec "$LASER" test '+module+'_test.lsrk')
    args = ['kmutate',module+'.lsrk','--root','.', '--jobs','2',
            '--max','40','--seed','1','--timeout','180','--out',path,'--run',test]
    command = clean(shlex.join(map(str,args)))
    key = inputs(module, directory, oracle, command)
    if cache.exists() and path.exists() and log.exists() and not os.getenv('CLI_FRESH_MUTATIONS'):
        prior = json.loads(cache.read_text())
        if (prior['inputs']==key and prior['exact3_pin']==evidence['exact3_pin']
                and prior['table']==digest(path) and prior['log']==digest(log)):
            entry = dict(name=name, cwd=clean(str(directory)), command=command,
                         exit=prior['exit'], reused=True, inputs_sha256=key,
                         audit_pin=prior['compiler_pin'])
            evidence['rungs']['2'].append(entry)
            print(name, 'reusing sample from', entry['audit_pin'], flush=True)
            return path, log.read_text(errors='replace'), entry
    path.unlink(missing_ok=True)
    cache.unlink(missing_ok=True)
    output = run(2,name,args,cwd=directory,**options)
    if not path.is_file():
        raise RuntimeError('missing audit output for '+module+': '+clean(output[-1000:]))
    entry = evidence['rungs']['2'][-1]
    entry.update(audit_pin=evidence['compiler_pin'],inputs_sha256=key)
    return path, output, entry


def retain(path, entry, evidence):
    # Only successful samples reach this point. Re-evaluate the raw
    # table and the current equivalence ledger on every cache hit.
    if entry.get('reused') or entry['exit'] not in (0,1):
        return
    log = path.parent/(entry['name']+'.log')
    meta = dict(inputs=entry['inputs_sha256'],exact3_pin=evidence['exact3_pin'],
                compiler_pin=entry['audit_pin'],exit=entry['exit'],
                table=digest(path),log=digest(log))
    tmp = path.with_suffix('.tmp')
    tmp.write_text(json.dumps(meta))
    tmp.replace(path.with_suffix('.json'))
