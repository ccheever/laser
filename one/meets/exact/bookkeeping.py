"""How many of the 4,031 conflicting pieces are not work of anybody's, but bookkeeping: recorded numbers, ids given in a row, one long line with a list."""
import json, collections, re
rows = [json.loads(l) for l in open('hunks.jsonl')]
R = [r for r in rows if r.get('ours') is not None]
NUM = re.compile(r'0x[0-9a-fA-F_]+|\b\d[\d_,.]*\b|\b[0-9a-f]{12,}\b')
strip = lambda ls: [NUM.sub('#', re.sub(r'\s+', ' ', l)).strip() for l in ls if l.strip()]
IDS = re.compile(r'"?\b(?:id|bit|tag|slot|index)"?\s*[:=]\s*(\d+)')
C, F, M = collections.Counter(), collections.defaultdict(collections.Counter), collections.defaultdict(set)
for r in R:
    b, o, t = (r['base'], r['ours'], r['theirs'])
    sb, so, st = strip(b), strip(o), strip(t)
    ids = lambda ls: set(IDS.findall('\n'.join(ls)))
    if so == st and o != t and so:
        k = 'both sides are the same but for numbers'
    elif (ids(o) - ids(b)) & (ids(t) - ids(b)):
        k = 'both took the same new number'
    elif len(o) == len(t) == len(b) == 1 and max(map(len, o + t)) > 200 and len(re.findall(r"[,|]", b[0])) > 5:
        k = 'one long line that lists many things'
    else:
        k = 'something else'
    C[k] += 1
    F[k][r['file']] += 1
    M[k].add(r['m'])
n = len(R)
allm = {r['m'] for r in rows}
for k, v in C.most_common():
    print(f'{v:5} {100 * v / n:5.1f}%  in {len(M[k]):4} of {len(allm)} merges  {k}')
    for f, c in F[k].most_common(7 if k != 'something else' else 0):
        print('          ', c, f)
book = set().union(*(M[k] for k in C if k != 'something else'))
print('merges with any of the first three', len(book), 'and with nothing but these', len(book - M['something else'] - {r['m'] for r in rows if r.get('ours') is None}))
