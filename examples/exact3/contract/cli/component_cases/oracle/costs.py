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
    return code+limits(fields)

def limits(fields):
    """Exercise each refusal code with simultaneous lower-priority faults."""
    tests=[
        (-4,dict(subjects=1,plan_nodes=1),0,0),
        (-4,dict(regions=1,instances=2),0,0),
        (-2,dict(plan_nodes=1),0,0),
        (-2,dict(instances=2),0,0),
        (-2,dict(looks=1),0,0),
        (-2,dict(resources=1),0,0),
        (-3,dict(inits=2),18446744073709551615,0),
        (-1,{},0,3),
        (1,{},0,4),
        (1,dict(inits=2),18446744073709551614,4),
    ]
    code=''
    for index,(expected,counts,pool,space) in enumerate(tests):
        code+=f'\npub fn test_cli_component_cases_cost_limit_{index}() -> bool:\n'
        code+='\tvar ids: FixedArray[u32,3]=fixed_new()\n\tids[1]=1\n\tids[2]=4294967295\n'
        # A single shared Code of length 1, charged twice but covered once.
        code+='\tvar words: FixedArray[u64,2]=fixed_new()\n\twords[0]=4294967296\n\twords[1]=4294967296\n'
        code+='\tvar dst: FixedArray[u64,4]=fixed_new()\n'
        args=['names: b"A"']
        for field in fields:
            name='ids' if field in ['instances','nodes','slots','actions','derives','regions'] else 'words'
            n=counts.get(field,3 if field=='instances' else 0)
            args.append(f'{field}: {name}.as_slice().take({n})')
        code+=f'\tlet n=cli_source_map_component_code_costs({",".join(args)},pool: {pool},edit dst: dst.as_mut_slice().take_mut({space}))\n'
        code+=f'\treturn n=={expected}'
        if expected==1: code+=f' and dst[3]=={pool+int(bool(pool))}'
        code+='\n'
    return code
