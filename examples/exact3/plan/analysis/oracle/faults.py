"""Compile one module's independent negative tests in a single laser test.
Each case gets its own changed declaration, its transitive callers and its
own replay function. Only unmodified dependencies and ROM are shared."""
import re

start=re.compile(r'^(?:pub )?(?:fn|const|record|sum) (\w+)',re.M)
word=re.compile(r'\b[A-Za-z_]\w*\b')

def cases(name,body,blob,replay,table):
    source=body+replay
    offsets=list(start.finditer(source))
    blocks={}
    for i,m in enumerate(offsets):
        end=offsets[i+1].start() if i+1<len(offsets) else len(source)
        blocks[m[1]]=source[m.start():end].replace('@export_abi\n','')
    identifiers={k:set(word.findall(v)) for k,v in blocks.items()}
    parts=[body, f'const PA_FIXTURE: Slice[u8]=b"{blob}"\n']
    names=[]
    for line in table.splitlines():
        group,old,new=line.split('\t')
        if group!=name: continue
        assert body.count(old)==1,old
        changed={k for k,v in blocks.items() if old in v}
        assert len(changed)==1,(old,changed)
        while True:
            more={k for k,v in identifiers.items() if changed & v}
            if more<=changed: break
            changed.update(more)
        assert 'pa_replay' in changed
        prefix=f'fault{len(names)}_'
        def rename(m):
            return prefix+m[0] if m[0] in changed else m[0]
        for k,v in blocks.items():
            if k in changed:
                parts.append(word.sub(rename,v.replace(old,new,1)))
        key=f'{name}_{len(names)}'
        parts.append(f'pub fn test_pa_{key}() -> u32:\n\tfacets no_gc, fuel\n\treturn {prefix}pa_replay(PA_FIXTURE)\n')
        names.append(key)
    assert names
    return '\n'.join(parts),names
