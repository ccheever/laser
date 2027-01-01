"""What Unison goes by: the text of a function and of all that it reaches, by names that are the file's own, without comments and places.

    python3 -B one/meets/reach.py PROGRAM.lsr OUT.json

`deep` is the hash of all that a function reaches, and `text` its own text, to see what names what the other side changed"""
import hashlib, json, re, sys
from pathlib import Path
MAIN, OUT = sys.argv[1:3]
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'r')); sys.setrecursionlimit(20000)
from program import Program
g = Program(Path(MAIN))
if g.errors: raise SystemExit(f'{len(g.errors)} mistakes')
sha = lambda x: hashlib.sha256(x.encode()).hexdigest()[:20]
lines, starts = {}, {}
for n, d in g.decls.items():
    starts.setdefault(d[1] >> 16, set()).add(int(re.search(r':(\d+)$', g.where(d[1])).group(1)))
starts = {f: sorted(s) for f, s in starts.items()}
def text(d):
    f = d[1] >> 16; at = int(re.search(r':(\d+)$', g.where(d[1])).group(1))
    if f not in lines: lines[f] = g.texts[f].split('\n') if isinstance(g.texts[f], str) else list(g.texts[f])
    later = [s for s in starts[f] if s > at]
    out = [re.sub(r'\s*//.*', '', l).rstrip() for l in lines[f][at - 1:(later[0] - 1 if later else None)]]
    return '\n'.join(l for l in out if l.strip())
own, key = {}, {}
for n, d in g.decls.items():
    if n in g.copies: continue
    own[n] = sha(text(d)); key[n] = Path(g.files[d[1] >> 16]).stem + '.' + str(n).split('__')[-1]
out = {}
for n, d in g.decls.items():
    if n in own and d[0] in ('fn', 'pub', 'law', 'anyfn'):
        reach = g.reach(n, True)
        out[str(n)] = dict(kind=str(d[0]), key=key[n], text=text(d), own=own[n], deep=sha('\n'.join(sorted(key[m] + ' ' + own[m] for m in reach if m in own))), reaches=len(reach))
Path(OUT).write_text(json.dumps(out)); print(len(out))
