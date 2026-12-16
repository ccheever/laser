"""Replay input and output rows. Each test batch has an independent verdict."""
import collections
from pathlib import Path

def blob(data):
    return 'b"'+''.join(f'\\x{i:02x}' for i in data)+'"'

def literal(h):
    return blob(b'' if h=='-' else bytes.fromhex(h))

def flag(value):
    return ['false','true'][int(value)]

def tests(text):
    groups=collections.defaultdict(list)
    table=None
    for line in text.splitlines():
        kind,*a,expected=line.split()
        if kind=='cell':
            expr=f'cp_data_mutation_cell(start: {a[0]}, index: {a[1]}, failed: {flag(a[2])})'
        elif kind=='step':
            expr=f'cp_data_rearm(due: {a[0]}, error: {a[1]})'
            expected=flag(expected)
        elif kind=='reserve':
            expr=f'cp_data_mutations(data: {flag(a[0])}, select: {a[1]}, count: {a[2]})'
        elif kind=='landing':
            expr=f'cp_data_probe_show(n: {a[0]}, same: {flag(a[1])}, landed: {flag(a[2])})'
        elif kind=='cutoff':
            count,budget,committed,refused,due,waiting,now=a
            expr=(f'cp_data_probe_delivery(count: {count}, budget: {budget}, committed: {flag(committed)}, '
                  f'refused: {refused}, due: {due}, waiting: {waiting}, now: {now}, '
                  f'writes: {blob(bytes(int(x) for x in expected.split(",") if x!="-"))})')
            expected='true'
        elif kind=='url':
            pattern,same,accepts,orig,frag=a
            expr=(f'cp_data_probe_url(pattern: {literal(pattern)}, orig: {literal(orig)}, fragment: {literal(frag)}, '
                  f'same: {flag(same)}, accepts: {flag(accepts)}, wanted: {literal(expected)})')
            expected='true'
        elif kind=='table':
            table=[list(map(int,field.split(','))) for field in (a[0],expected)]
            continue
        elif kind=='types':
            expr=f'cp_data_types_compatible(old: t.as_slice(), fields: f.as_slice(), fresh: t.as_slice(), names: f.as_slice(), left: {a[0]}, right: {a[1]})'
            expected=flag(expected)
        elif kind=='depth':
            expr=f'cp_data_probe_depth({a[0]})'
            expected=flag(expected)
        else: raise ValueError(line)
        groups[kind].append(f'\tif {expr}!={expected}: return false\n')
    result=Path('oracle/private.lsrk').read_text()+Path('oracle/probes.lsrk').read_text()+Path('oracle/cursor.lsrk').read_text()+Path('oracle/journal.lsrk').read_text()
    for kind,cases in groups.items():
        for k in range(0,len(cases),25):
            result+=f'\npub fn test_cp_data_{kind}_batch_{k}() -> bool:\n\tfacets fuel\n'
            if kind=='types':
                for name,values in zip('tf',table):
                    result+=f'\tvar {name}: FixedArray[u32,{len(values)}]=fixed_new()\n'
                    result+=''.join(f'\t{name}[{i}]={v}\n' for i,v in enumerate(values))
            result+=''.join(cases[k:k+25])+'\treturn true\n'
    return result
