from replay import words,literal,test
import json


def catalog(rows):
    code='from "catalog.lsrk" import cli_catalog, cli_path_keys\n'
    for i,row in enumerate(rows.splitlines()):
        text,ends,data,dst,varied=map(json.loads,row.split('\t'))
        lines=words('data',data)+words('ends',ends)
        lines+=[f'var dst: FixedArray[u32, {len(dst)}]=fixed_new()',
                f'var varied: FixedArray[u32, {len(varied)}]=fixed_new()']
        call=f'cli_catalog(text: {literal(text)}, ends: ends.as_slice().take({len(ends)}), edit data: data.as_mut_slice().take_mut({len(data)}), edit dst: dst.as_mut_slice()'
        lines+=[f'if {call}.take_mut({len(dst)-1}), edit varied: varied.as_mut_slice())!=-1: return false',
                f'if {call}, edit varied: varied.as_mut_slice().take_mut({len(varied)-1}))!=-1: return false',
                f'if {call}, edit varied: varied.as_mut_slice())!={len(dst)}: return false']
        for name,answers in [('dst',dst),('varied',varied)]:
            lines += [f'if {name}[{j}]!={x}: return false' for j,x in enumerate(answers)]
        code+=test('catalog_'+str(i),lines)
    return code.replace('\tfacets no_gc, fuel\n','')
