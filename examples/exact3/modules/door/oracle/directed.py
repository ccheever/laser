"""Compile independent, single-edit copies of call chains in one K test unit."""
import re
from pathlib import Path

def family(body, tests):
    # Keep one copy of every unmodified helper. A case gets a private copy
    # of the changed function and every caller on the path from its test.
    common=body.split('owner DoorStore:')[0]+'\n'+Path('oracle/replay.lsrk').read_text()
    functions={m[1]:m[0].removeprefix('pub ') for m in re.finditer(
        r'(?m)^(?:pub )?fn (\w+)\([^\n]*\n(?:[ \t].*\n|\n)*',common+'\n')}
    def calls(src):
        return set(re.findall(r'\b(\w+)\(',src)) & functions.keys()
    graph={name:calls(src)-{name} for name,src in functions.items()}
    keys=[]
    pieces=[common]
    changed=[common]
    for i,line in enumerate(Path('oracle/mutations').read_text().splitlines()):
        case,old,new=line.split('\t')
        assert common.count(old)==1 and old!=new, (case,old)
        target,=[name for name,src in functions.items() if old in src]
        test=tests[case]
        selected=set(calls(test))
        while True:
            more=set().union(*(graph[name] for name in selected))-selected
            if not more: break
            selected.update(more)
        assert target in selected, (case,target)
        private={target}
        while True:
            more={name for name in selected-private if graph[name] & private}
            if not more: break
            private.update(more)
        def rename(s):
            return re.sub(r'\b(\w+)(?=\()',lambda m: f'door_m{i}_'+m[1] if m[1] in private else m[1],s)
        for name in sorted(private):
            src=functions[name]
            pieces.append(rename(src))
            changed.append(rename(src.replace(old,new,1) if name==target else src))
        test=rename(re.sub(r'pub fn test_\w+\(',f'pub fn test_seed_{i}(',test))
        keys.append(case+' '+old)
        pieces.append(test)
        changed.append(test)
    assert len(set(keys))==len(keys)
    return keys,'\n'.join(pieces),'\n'.join(changed)
