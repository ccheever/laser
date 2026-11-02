#!/usr/bin/env python3
"""Price independent module replay from measured declaration weights, without Lean.
Usage, repo root: python3 showcase/checking/parallel.py lz4 Lz4W.Headline
Requires imports.py, analyze.py and dependence.py outputs under raw/cc0.
Models cached declarations at zero cost and ignores import/startup overhead.
The result is an ideal scheduling bound, not a measured parallel replay.
"""
import functools, heapq, json, sys
from collections import defaultdict
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]

def main():
    prefix,target=sys.argv[1:]
    raw=ROOT/'raw/cc0'
    graph=json.loads((raw/'source-closures.json').read_text())[target]['local_imports']
    affected=set(json.loads((raw/(prefix+'-dependence.json')).read_text())['affected'])
    profiles=json.loads((raw/'derived.json').read_text())['profiles']
    profile=profiles.get(prefix+'-project',profiles.get(prefix+'-image'))
    weights=defaultdict(float)
    for decl in profile['declarations']:
        if decl['name'] in affected: weights[decl['module']]+=decl['seconds']
    unknown=set(weights)-set(graph)
    if unknown: raise SystemExit('source scan missed weighted modules: '+repr(unknown))
    successors=defaultdict(list)
    for name,deps in graph.items():
        for dep in deps: successors[dep].append(name)
    @functools.lru_cache(None)
    def critical(name):
        return weights[name]+max((critical(dep) for dep in graph[name]),default=0)
    @functools.lru_cache(None)
    def downstream(name):
        return weights[name]+max((downstream(n) for n in successors[name]),default=0)
    def schedule(workers):
        remaining=set(graph); done=set(); running=[]; now=0
        while remaining or running:
            ready=sorted((n for n in remaining if all(d in done for d in graph[n])),
                         key=lambda n:(-downstream(n),n))
            zero=False
            while ready and len(running)<workers:
                name=ready.pop(0); remaining.remove(name)
                if weights[name]==0:
                    done.add(name); zero=True; break
                heapq.heappush(running,(now+weights[name],name))
            if zero: continue
            if not running: raise SystemExit('cyclic or incomplete module graph')
            now=running[0][0]
            while running and running[0][0]<=now:
                _,name=heapq.heappop(running); done.add(name)
        return now
    result={'target':target,'total_kernel_seconds':sum(weights.values()),
            'critical_path_seconds':max(critical(n) for n in graph),
            'ideal_schedule_seconds':{str(n):schedule(n) for n in [1,2,4]},
            'weighted_modules':dict(sorted(weights.items(),key=lambda x:-x[1]))}
    (raw/(prefix+'-parallel.json')).write_text(json.dumps(result,indent=2))
    print(json.dumps({k:v for k,v in result.items() if k!='weighted_modules'},indent=2))

if __name__=='__main__':main()
