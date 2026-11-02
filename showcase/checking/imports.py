#!/usr/bin/env python3
"""Inspect local source import closures without invoking Lean.
Usage, repo root: python3 showcase/checking/imports.py [MODULE ...]
Writes raw/cc0/source-closures.json. This is a source scan, cross-checkable
against profiler .modules.tsv inventories; the compiler's inventory is authoritative.
"""
import collections,json,re,subprocess,sys
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]

def main():
    roots=[p.name for p in ROOT.glob('validator*') if p.is_dir()]
    roots+=['showcase/lexer/fragment/ir','showcase/lexer/arm-d/experiments']
    paths=subprocess.check_output(['rg','--files','-g','*.lean',*roots],cwd=ROOT,text=True).splitlines()
    index={};packages={}
    for p in paths:
        path=Path(p)
        if p.startswith('showcase/lexer/fragment/ir/'):
            name=str(path.relative_to('showcase/lexer/fragment/ir'))[:-5].replace('/','.')
        elif p.startswith('showcase/lexer/arm-d/experiments/'):
            name=str(path.relative_to('showcase/lexer/arm-d/experiments'))[:-5].replace('/','.')
        else: name=str(Path(*path.parts[1:]))[:-5].replace('/','.')
        index[name]=path;packages[name]=path.parts[0]
    edges={}
    for n,p in index.items():
        text=(ROOT/p).read_text()
        edges[n]=re.findall(r'(?m)^\s*(?:public\s+|meta\s+)?import\s+(?:all\s+)?([A-Za-z0-9_.]+)',text)
    result={}
    for target in sys.argv[1:] or ['Layout.Dscan.Integration.Axioms','Lz4W.Headline']:
        seen=set();queue=collections.deque([target]);parent={target:None}
        while queue:
            n=queue.popleft()
            if n in seen:continue
            seen.add(n)
            for dep in edges.get(n,[]):
                if dep not in parent:parent[dep]=n
                if dep not in seen:queue.append(dep)
        chain=[];cur='ZContract'
        if cur in seen:
            while cur is not None:chain.append(cur);cur=parent[cur]
            chain.reverse()
        counts=collections.Counter(packages[n] for n in seen if n in packages)
        result[target]={'local_modules':sorted(n for n in seen if n in index),
                        'source_paths':{n:str(index[n]) for n in sorted(seen) if n in index},
                        'local_imports':{n:[d for d in edges[n] if d in index] for n in sorted(seen) if n in index},
                        'external_modules':sorted(n for n in seen if n not in index),
                        'package_counts':dict(counts),'chain_to_ZContract':chain,
                        'imports_S4V2R_Axioms':'S4V2R.Axioms' in seen}
    (ROOT/'raw/cc0/source-closures.json').write_text(json.dumps(result,indent=2))
    for n,v in result.items():print(n,len(v['local_modules']),v['package_counts'],v['chain_to_ZContract'])
    return 0

if __name__=='__main__':sys.exit(main())
