"""Catch stale or ambiguous mutation targets before starting the long replays."""
import hashlib
import json
import os
import tempfile
from pathlib import Path

from production import assemble
from source import groups
from mutations import mutation_modules


def digest(data):
    return hashlib.sha256(data).hexdigest()


def validate(root):
    counts = {}
    for row in groups(root):
        group = row['group']
        if group == 'rotation' or not (root / group).is_dir():
            continue
        payload = group == 'payload'
        oracle = (root if payload else root / group) / 'oracle'
        with tempfile.TemporaryDirectory(dir=os.getenv('TMPDIR')) as tmp:
            work = Path(tmp)
            bodies = [assemble(root, work, {group})]
            if payload:
                # The same edits also run against the joined graph.
                joined = assemble(root, work)
            bodies.extend(mutation_modules(work, group).values())
        seeds = json.loads((oracle / 'seeds.json').read_bytes())
        keys = set()
        for index, (old, new) in enumerate(seeds):
            hits = sum(body.count(old) for body in bodies)
            if payload and joined.count(old) + sum(s.count(old) for s in bodies[1:]) != 1:
                raise ValueError(f'joined payload seed {index} matches {joined.count(old)} sites')
            if hits != 1 or old == new:
                raise ValueError(f'{group} seed {index} matches {hits} sites for {old!r} -> {new!r}')
            keys.add(digest(json.dumps([old, new], separators=(',', ':')).encode()))
        assert len(keys) == len(seeds), group
        targets = oracle / 'witnesses.json'
        if targets.is_file():
            witnesses = json.loads(targets.read_bytes())
            cases = (oracle / 'vectors.jsonl').read_bytes().splitlines()
            assert set(witnesses) <= keys, group
            assert set(witnesses.values()) <= {'private', *map(digest, cases)}, group
        counts[group] = len(seeds)
    return counts


if __name__ == '__main__':
    print(json.dumps(validate(Path.cwd()), sort_keys=True))
