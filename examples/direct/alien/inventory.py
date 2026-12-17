"""Reproduce the source counts in LLP 0046.045.005 and .006."""
from collections import defaultdict
from pathlib import Path
import re
import subprocess as sp

if not __debug__:
    raise RuntimeError('Use Python with assertions enabled')

ROOT=Path(__file__).resolve().parents[3]
EX=ROOT/'examples'


def clean(s):
    return '\n'.join(x.partition('//')[0].strip() for x in s.splitlines()
                     if x.partition('//')[0].strip())


def size(s):
    return len(s.splitlines()),len(re.findall(r'\w+|->|==|!=|<=|>=|[^\s]',s))


def lengths():
    for name,fn in [('stereo','matrix'),('tile','transpose_tiles')]:
        text=(EX/f'direct/{name}/{name}.lsrk').read_text()
        start=text.index(f'fn {fn}(')
        old=clean(text[start:])
        assert old.count('requires src.len==dst.len')==1
        assert 'if src.len!=dst.len: return 0' in old
        proposed=old.replace(fn+'(',fn+'[len N](',1).replace('requires src.len==dst.len\n','')
        proposed=proposed.replace('Slice[u32]','Slice[u32,N]',2)
        assert old.split('pub fn ')[1]==proposed.split('pub fn ')[1]
        assert proposed.count('Slice[u32,N]')==2
        print(fn,size(old),size(proposed))


def inventory():
    paths=sp.check_output(['git','ls-files','examples/*.lsrk'],cwd=ROOT,text=True).splitlines()
    seen=defaultdict(lambda:defaultdict(list))
    total=0
    for path in paths:
        source=(ROOT/path).read_text()
        for m in re.finditer(r'^(?:pub )?fn (\w+)([^\n]*\n(?:[ \t].*\n|\n)*)',source,re.M):
            body=clean(m[2])
            if 'Slice' not in body:
                continue
            total+=1
            for ty in ('u32','u64'):
                # Vary even one occurrence or all occurrences of a column width.
                slots=list(re.finditer(r'Slice\s*\[\s*'+ty+r'\s*\]',body))
                for chosen in [[s] for s in slots]+([slots] if len(slots)>1 else []):
                    normalized=body
                    for s in reversed(chosen):
                        normalized=normalized[:s.start()]+'Slice[T]'+normalized[s.end():]
                    seen[re.sub(r'\s+','',normalized)][ty].append((path,m[1]))
    print('files',len(paths),'functions with Slice',total)
    print('possible pairs',[dict(v) for v in seen.values() if len(v)==2])


if __name__=='__main__':
    lengths()
    inventory()
