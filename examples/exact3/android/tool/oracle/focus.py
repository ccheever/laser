"""Join a whole mutation target, its dependencies and its committed examples."""
from pathlib import Path
import re
import parts, hybrid

def declarations(paths):
    for path in paths:
        source=path.read_text()
        starts=list(re.finditer(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) (\w+)',source))
        for i,m in enumerate(starts):
            end=starts[i+1].start() if i+1<len(starts) else len(source)
            yield m[1],source[m.start():end],path.stem

def program(group,literal):
    base=[Path('vendor/base/'+s+'.lsrk') for s in 'text fields radix number pull json digest toml/position toml/reader'.split()]
    files=base+sorted(Path('.').glob('*.lsrk'))+sorted(Path('native_views').glob('*.lsrk'))
    # Table decoders and replay helpers are declarations, not tests.
    helpers=[Path('oracle/tables.lsrk'),Path('oracle/dex_table.lsrk'),Path('oracle/game_table.lsrk'),Path('oracle/hybrid_table.lsrk'),Path('oracle/abi_edges.lsrk')]
    files+=helpers
    units=list(declarations(files))
    defs={name:body for name,body,_ in units}
    assert len(defs)==len(units)
    target={name for name,_,stem in units if stem==group and not name.startswith('test_')}
    assert target,group
    tests=[body for _,body,_ in declarations([Path('oracle/state.lsrk')]) if re.search(r'\btest_at_(?!capacity)',body)]
    tests+=[body for name,body,_ in declarations(helpers) if name.startswith('test_')]
    tests.extend(parts.replay(literal))
    tests.extend(hybrid.replay(literal))
    tests.extend(hybrid.replay_after(literal))
    if group=='world_table':
        for i,row in enumerate(Path('oracle/world.vec').read_text().splitlines()):
            value,status=row.split(' ')
            tests.append('pub fn test_world_%d() -> bool:\n\treturn at_world_stem(%s)==%s\n'%(i,literal(bytes.fromhex(value)),status))
    def refs(text):
        return set(re.findall(r'\b\w+\b',text)) & defs.keys()
    # A test is selected when the target is reachable from it through any
    # chain of calls, not only when the test names a target function.
    closure={}
    def reach(name):
        if name not in closure:
            closure[name]=set()
            seen={name}
            pending=[name]
            while pending:
                for other in refs(defs[pending.pop()])-seen:
                    seen.add(other)
                    pending.append(other)
            closure[name]=seen
        return closure[name]
    selected=[fn for fn in tests if any(reach(n)&target for n in refs(fn))]
    assert selected,group
    extra=Path('oracle/guards',group+'.lsrk')
    if extra.exists(): selected.append(extra.read_text())
    required=target|refs('\n'.join(selected))
    pending=list(required)
    while pending:
        names=refs(defs[pending.pop()])-required
        required.update(names)
        pending.extend(names)
    return [body for name,body,_ in units if name in required and not name.startswith('test_')]+selected
