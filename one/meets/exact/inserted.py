"""Where both sides put something new at the same place: what did the person who merged make of it?"""
import json, collections, re
rows = [json.loads(l) for l in open('hunks.jsonl')]
norm = lambda ls: [re.sub(r'\s+', ' ', l).strip() for l in ls if l.strip()]
code = re.compile(r'\.(rs|swift|js|mjs|ts|kt|java|c|h|m|cs)$')
C, D = collections.Counter(), collections.Counter()
ex = collections.defaultdict(list)
for r in rows:
    if r.get('ours') is None or not code.search(r['file']): continue
    b, o, t = norm(r['base']), norm(r['ours']), norm(r['theirs'])
    if b or not o or not t: continue
    if r.get('res') is None: C['the piece could not be found again'] += 1; continue
    x = norm(r['res'])
    if o == t: k = 'the same on both sides'
    elif x == o + t or x == t + o: k = 'both, one after the other, unchanged'
    elif sorted(x) == sorted(o + t): k = 'both, all lines of both and no others, mixed'
    elif x == o or x == t: k = 'only one of the two'
    elif set(o) <= set(x) and set(t) <= set(x): k = 'both, with new lines around them'
    elif set(x) <= set(o) | set(t): k = 'some lines of both, none new'
    else: k = 'changed'
    C[k] += 1; ex[k].append(r)
n = sum(C.values())
print(n, 'places in code where both sides put something new')
for k, v in C.most_common(): print(f'{v:5} {100 * v / n:5.1f}%  {k}')
only = ex['only one of the two']
sub = sum(set(norm(r['ours'])) <= set(norm(r['theirs'])) or set(norm(r['theirs'])) <= set(norm(r['ours'])) for r in only)
sim = lambda r: len(set(norm(r['ours'])) & set(norm(r['theirs']))) / max(1, min(len(set(norm(r['ours']))), len(set(norm(r['theirs'])))))
print('of "only one of the two":', len(only), 'one contains the other in', sub, '; at least half of the lines shared in', sum(sim(r) >= .5 for r in only))
