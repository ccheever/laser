"""The names in the one long line of apple/Cargo.toml: did the author write the union of both edits? Reads hunks.jsonl."""
import collections
import json
import re

rows = [json.loads(l) for l in open('hunks.jsonl')]
name = lambda ls: set(re.findall(r'cfg\(([^()]*(?:\([^()]*\))?)\)', ' '.join(ls or [])))
said = collections.Counter()
for r in rows:
    if r['file'] == 'apple/Cargo.toml' and r.get('ours'):
        b, o, t, x = (name(r[z]) for z in ('base', 'ours', 'theirs', 'res'))
        said['the union' if x == (o & t) | (o - b) | (t - b) else 'something else'] += 1
print(sum(said.values()), 'conflicts in apple/Cargo.toml, resolved as', dict(said))
files = collections.defaultdict(set)
for r in rows:
    files[r['m']].add(r['file'])
print('merges with a conflict there', sum('apple/Cargo.toml' in f for f in files.values()), 'and nowhere else', sum(f == {'apple/Cargo.toml'} for f in files.values()))
