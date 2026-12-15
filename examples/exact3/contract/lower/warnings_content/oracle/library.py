from pathlib import Path
import os,re,shutil

root=Path(__file__).resolve().parent.parent

def join(work):
    parts=['vendor/base/'+s+'.lsrk' for s in ['fields','text','radix','number']]
    parts+=(root/'sources.txt').read_text().splitlines()
    lines=[]
    for rel in parts:
        source=(root/rel).read_text().expandtabs(2)
        lines.extend(x for x in source.splitlines() if not x.startswith('from '))
    code='\n'.join(lines)+'\n'
    shared=root.parent/'types.lsrk'
    if not shared.exists() and 'WC_SHARED_TYPES' in os.environ:
        shared=Path(os.environ['WC_SHARED_TYPES'])
    if shared.exists():
        shutil.copyfile(shared,work/'types.lsrk')
        names=re.findall(r'^pub record (Cl\w+):',shared.read_text(),re.M)
        used=set(re.findall(r'\bCl\w+',code))
        code=''.join(f'from "types.lsrk" import {x}\n' for x in names if x in used)+code
    return code

def tests(rows,literal):
    text=(root/'oracle/replay.lsrk').read_text()
    for i in range(0,len(rows),12):
        text+=f'\npub fn test_cl_wc_cases_{i}() -> bool:\n  facets no_gc, fuel\n'
        for row in rows[i:i+12]:
            op,src,out=row.split('\t')
            text+=f'  if not cl_wc_replay(op:{op},t:{literal(src)},want:{literal(out)}): return false\n'
        text+='  return true\n'
    if any(row.startswith('21\t') for row in rows):
        text+="\n"+(root/"repro/count-scope.lsrk").read_text()
        for i,line in enumerate((root/'oracle/scopes.tsv').read_text().splitlines()):
            src,want=line.split('\t')
            text+=f'\npub fn test_cl_wc_scope_{i}() -> bool:\n  facets no_gc, fuel\n'
            text+=f'  return cl_wc_plan_is(t:{literal(src)},want:{literal(want)})\n'
    return text
