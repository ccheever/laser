"""Replay one independently compiled Wasm edit per job, in manifest order."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import shutil
import tempfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def mutation_modules(work, group):
    # Keep the same witnesses when an operation moves to a sibling module.
    names = {'payload': ['xtc_entries.lsrk'], 'catalog': ['catalog_history.lsrk'], 'origin': ['xtc_floor.lsrk', 'xtc_authenticated.lsrk']}
    return {name: (work / name).read_text() for name in names.get(group, [])}


def compare_seeds(oracle, work, source, raw, body, single, wasm, rungs):
    group = oracle.parent.name
    counts = rungs['2']
    manifest = (oracle / 'seeds.json').read_bytes()
    seeds = json.loads(manifest)
    counts.update(refused=0, seeds_sha256=sha(manifest))
    keys = [sha(json.dumps(seed, separators=(',', ':')).encode()) for seed in seeds]
    assert len(set(keys)) == len(keys)
    # A previous full run fixes the exact input that must reject this change.
    # Unpinned edits must exercise the whole replay. Storage always uses it.
    witnesses = {}
    if single is not None:
        pinned = (oracle / 'witnesses.json').read_bytes()
        witnesses = json.loads(pinned)
        counts.update(witnesses_sha256=sha(pinned), targeted_assertions=len(witnesses))
    ids = {sha(row): n for n, row in enumerate(raw.splitlines(), 2)}
    ids['private'] = 1
    assert set(witnesses) <= set(keys) and set(witnesses.values()) <= set(ids)
    from seed_cache import reuse, proof
    if reuse(oracle.parents[1], group, work, source, rungs, len(seeds)):
        counts['refused'] = len(seeds)
        return
    modules = mutation_modules(work, group)
    siblings = [p for p in work.glob('*.lsrk') if p.name != 'cases.lsrk']

    def compare(item):
        index, (old, new) = item
        log = {'1': {'commands': []}, '2': {'commands': []}}
        try:
            assert old != new and source.count(old) + sum(text.count(old) for text in modules.values()) == 1, old
            with tempfile.TemporaryDirectory(dir=work) as tmp:
                directory = Path(tmp)
                for path in siblings:
                    shutil.copyfile(path, directory / path.name)
                for name, text in modules.items():
                    if old in text:
                        (directory / name).write_text(text.replace(old, new))
                witness = witnesses.get(keys[index])
                replay = body if witness is None else single(ids[witness])
                wasm(source.replace(old, new) + replay, True, directory, log)
                if witness is not None:
                    cmd = log['2']['commands'][-1]
                    cmd['witness'] = witness
                    assert cmd['expected'] == f'{group} assertion {ids[witness]}', cmd
        except Exception as error:
            return log, error
        return log, None

    # No shared writable replay module, Wasm output, or result list. Consume
    # in seed order so scheduling cannot change which failure is reported.
    workers = min(2, max(1, int(os.environ.get('CARGO_BUILD_JOBS', '1'))))
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for first in range(0, len(seeds), 40):
            batch = enumerate(seeds[first:first+40], first)
            jobs = [pool.submit(compare, item) for item in batch]
            for index, job in enumerate(jobs, first):
                log, error = job.result()
                for rung, entries in log.items():
                    for cmd in entries['commands']:
                        rungs[rung]['commands'].append(dict(cmd, seed=index))
                if error is not None:
                    for pending in jobs[index-first+1:]:
                        pending.cancel()
                    raise RuntimeError(f'seed {index} ({seeds[index][0]!r}) failed: {error}') from error
                counts['refused'] += 1
    counts['mutation_commands_sha256'] = proof(rungs, len(seeds))
