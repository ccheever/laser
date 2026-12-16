"""Retain completed kmutate samples in scratch across compiler changes."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil


def inputs(module, directory, oracle, command, *, imports=True):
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
        if imports:
            pending.extend(re.findall(r'^\s*from "([^"]+)" import ', data.decode(), re.M))
    for path in sorted(oracle.glob('*.tsv')):
        files[path.name] = digest(path)
    # A module-specific transcript affects only its own replay. The
    # shared group vectors above remain part of every sample.
    for path in sorted((oracle/module).glob('*.tsv')):
        files[str(path.relative_to(oracle))] = digest(path)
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
    # A provider snapshot can change even when both the sampled file
    # and its complete test program and transcripts remain identical.
    # Preserve the original closure hash in that case, and separately
    # identify the current one. Normal replays always use today's join.
    replay = inputs(module, directory, oracle, command, imports=False)
    if cache.exists() and path.exists() and log.exists() and not os.getenv('CLI_FRESH_MUTATIONS'):
        prior = json.loads(cache.read_text())
        if ((prior['inputs']==key or prior.get('replay')==replay)
                and prior['exact3_pin']==evidence['exact3_pin']
                and prior['table']==digest(path) and prior['log']==digest(log)):
            entry = dict(name=name, cwd=clean(str(directory)), command=command,
                         exit=prior['exit'], reused=True, inputs_sha256=prior['inputs'],
                         audit_pin=prior['compiler_pin'])
            if prior['inputs']!=key:
                entry.update(current_inputs_sha256=key, replay_sha256=replay)
            evidence['rungs']['2'].append(entry)
            print(name, 'reusing sample from', entry['audit_pin'], flush=True)
            return path, log.read_text(errors='replace'), entry
    path.unlink(missing_ok=True)
    cache.unlink(missing_ok=True)
    # Two mutation workers plus the native checks from other active
    # groups must fit in the lane's four heavy process slots. Coordinate
    # independent group commands as well as the aggregate driver.
    gate = Path(os.environ['CARGO_TARGET_DIR'])/'cli-mutations.lock'
    with gate.open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        output = run(2,name,args,cwd=directory,**options)
    if not path.is_file():
        raise RuntimeError('missing audit output for '+module+': '+clean(output[-1000:]))
    entry = evidence['rungs']['2'][-1]
    entry.update(audit_pin=evidence['compiler_pin'],inputs_sha256=key,replay_sha256=replay)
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
    if 'replay_sha256' in entry:
        meta['replay'] = entry['replay_sha256']
    tmp = path.with_suffix('.tmp')
    tmp.write_text(json.dumps(meta))
    tmp.replace(path.with_suffix('.json'))
