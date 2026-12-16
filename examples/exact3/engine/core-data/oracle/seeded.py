"""Compile independent edits together, sharing only unchanged declarations.

For each edit give the target and all its callers private names. Run the
unmodified cases first. Stop each mutant at its first failing vector.
"""
import json, re
from pathlib import Path
from focus import focused
from native import complete

def variants(raw,vectors,edits='oracle/mutations.tsv'):
    program=raw+vectors
    blocks=re.split(r'(?m)(?=^(?:pub )?fn \w+\()',program)
    units={}
    for chunk in blocks[1:]:
        name=re.match(r'(?:pub )?fn (\w+)',chunk)[1]
        body=re.split(r'(?m)^(?:@|(?:pub )?(?:record|const|sum) )',chunk,1)[0]
        units[name]=body.rstrip()+'\n'
    callers={n:set() for n in units}
    for name,body in units.items():
        for fn in set(re.findall(r'\b(\w+)\(',body)) & units.keys():
            callers[fn].add(name)
    cases={n for n in units if n.startswith('test_')}
    assert len(cases)==program.count('pub fn test_')
    for index,line in enumerate(Path(edits).read_text().splitlines(),1):
        old,new=line.split('\t')
        target=re.findall(r'(?m)^(?:pub )?fn (\w+)',raw[:raw.index(old)])[-1]
        assert old in units[target],(target,old)
        affected={target}
        pending=[target]
        while pending:
            extra=callers[pending.pop()]-affected
            affected.update(extra)
            pending.extend(extra)
        assert affected & cases,target
        tag=f'f{index}_'
        def rename(m):
            n=m[1]
            return (('test_' if n in cases else '')+tag+n) if n in affected else n
        parts=[]
        for n,body in units.items():
            if n not in affected: continue
            if n==target: body=body.replace(old,new,1)
            if n not in cases: body=body.removeprefix('pub ')
            parts.append(re.sub(r'\b(\w+)(?=\()',rename,body))
        yield tag,old,new,target,''.join(parts)

def reject_faults(run,laser,scratch,raw,vectors,table='oracle/mutations.tsv'):
    edits=list(variants(raw,vectors,table))
    refused=[]
    for start in range(0,len(edits),21):
        batch=edits[start:start+21]
        source=scratch/f'faults{start}.lsrk'
        wasm=source.with_suffix('.wasm')
        source.write_text(raw+vectors+''.join(x[-1] for x in batch))
        run(laser,'build',source,'--target=wasm32','--release','--lean','-o',wasm)
        failures=json.loads(run('node','oracle/faults.js',wasm))
        assert failures.keys()=={x[0] for x in batch}
        for tag,old,new,target,_ in batch:
            witness=failures[tag]
            if witness is None:
                # A survivor gets the full focused native and Pilot check.
                mutant=scratch/'mutant.lsrk'
                subset=focused(raw+vectors,{target})
                assert old in subset
                mutant.write_text(subset.replace(old,new,1))
                verdict=json.loads(run(laser,'test',mutant,'--json',reject=True))
                complete(verdict,mutant)
                assert not verdict['ok'] and verdict['failed']>0,(target,old,new)
                witness=next(t['name'] for t in verdict['entries'][0]['tests'] if t['status']=='failed')
            refused.append([old,new,witness,target])
    return refused
