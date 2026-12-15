import json
from pathlib import Path


def array(code,name,values,capacity=0,ty='u32'):
    code.append(f'var {name}: FixedArray[{ty},{max(1,len(values),capacity)}]=fixed_new()')
    for i,x in enumerate(values):
        if x: code.append(f'{name}[{i}]={int(x)}')
    return f'{name}.as_slice().take({len(values)})'


def tests(literal):
    blocks=[]
    for i,line in enumerate(Path('oracle/entry.jsonl').read_text().splitlines()):
        data,rows,(status,known,info),reads=json.loads(line)
        block=[]
        labels='sources resources inputs slots derives mutations refreshes'.split()
        args=', '.join(k+': '+array(block,k,v) for k,v in zip(labels,rows))
        array(block,'outcome',[],len(rows[1])//5+2)
        array(block,'found',[],len(reads))
        block.append(f'let raw={literal(data)}')
        block.append(f'let status=web_rust_bake_entry_new(code: raw, {args}, edit result: outcome.as_mut_slice())')
        block.append(f'if status!={status}: return false')
        if not status:
            for j,v in enumerate(known):
                block.append(f'if outcome[{j+2}]!={int(v)}: return false')
        block.append(f'if web_data_reads(code: raw, edit reads: found.as_mut_slice())!={len(reads)}: return false')
        for j,v in enumerate(reads):
            block.append(f'if found[{j}]!={v}: return false')
        block.append('return true')
        blocks.append(f'pub fn test_web_data_entry_{i}() -> bool:\n\t'+'\n\t'.join(block))
    return '\n'.join(blocks)+'\n'
