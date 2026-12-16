"""Replay the actual plan and owner columns on the locations implementation."""
import gzip, json, struct, shutil
from pathlib import Path

def packed(row,width):
    values=struct.pack('<'+{8:'B',32:'I',64:'Q'}[width]*len(row),*row)
    return 'b"'+''.join('\\x%02x'%v for v in values)+'"'

def cases(root):
    expected=[e[3] for _,e in map(json.loads,gzip.open(root/'oracle/trace.jsonl.gz')) if e[0]=='costs']
    columns=list(map(json.loads,gzip.open(root/'oracle/costs.jsonl.gz')))
    assert len(columns)==len(expected)
    fields='instances nodes plan_nodes bindings handlers args surfaces surface_args looks slots actions derives regions inits bodies computed resources subjects'.split()
    code=(root.parent/'locations/map/component_costs.lsrk').read_text()
    code='from "text.lsrk" import base_validate, base_compare\nconst CLI_LOC_NONE: u32=4294967295\n'+code
    for ix,(row,answer) in enumerate(zip(columns,expected)):
        code+=f'\npub fn test_cli_component_cases_cost_{ix}() -> bool:\n\tfacets no_gc, fuel\n'
        code+=f'\tlet names={packed(row[0],8)}\n'
        params=['names:']
        assert len(row)==len(fields)+2
        for field,values in zip(fields,row[1:-1]):
            w=32 if field in ['instances','nodes','slots','actions','derives','regions'] else 64
            n=len(values)
            code+=f'\tvar buf_{field}: FixedArray[u{w},{max(1,n)}]=fixed_new()\n'
            if n:
                code+=f'\tlet raw_{field}={packed(values,w)}\n'
                code+=f'\tfor i in 0..<{n}: buf_{field}[i]=raw_{field}.read_u{w}_le(i*{w//8})\n'
            params.append(f'{field}: buf_{field}.as_slice().take({n})')
        code+=f'\tvar dst: FixedArray[u64,{4*len(answer)}]=fixed_new()\n'
        args=','.join(params)
        code+=f'\tlet n=cli_source_map_component_code_costs({args},pool: {row[-1]},edit dst: dst.as_mut_slice())\n'
        code+=f'\tif n!={len(answer)}: return false\n'
        for j,(name,count,total) in enumerate(answer):
            a=4*j
            code+=f'\tif dst[{a+1}]!={len(name.encode())} or not names.eq_at(as_u32(dst[{a}]),{packed(name.encode(),8)}): return false\n'
            code+=f'\tif dst[{a+2}]!={count} or dst[{a+3}]!={total}: return false\n'
        code+='\treturn true\n'
    return code
