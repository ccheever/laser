"""Compare the real plan decoder and private web functions on generated plans."""
from pathlib import Path
import json,re
def source(src):
    def body(file,name):
        return re.search(r'(?ms)^(?:pub\(crate\) )?fn '+name+r'\b.*?^}$',(src/(file+'.rs')).read_text())[0]
    return '\n'.join(['mod graph {',Path('oracle/graph.rs').read_text(),body('region_tx','worth_splitting'),
             body('region_tx','build_canonical_session'),'mod active {use super::*;',
             body('active','walk'),body('active','visit'),body('active','access'),
             'fn resource_inputs(_: &Plan, list:&[Code])->Vec<Code>{list.to_vec()}','}', '}'])

def tests():
    for i,line in enumerate(Path('oracle/graph.jsonl').read_text().splitlines()):
        args,expected=json.loads(line)
        out=[f'pub fn test_web_transaction_graph_{i}() -> bool:', '\tfacets fuel']
        names=['guards','nodes','regions','bindings','derives','inputs','ends','strings']
        for name,values in zip(names,args[2:]):
            out.append(f'\tvar {name}: FixedArray[u32,{max(1,len(values))}]=fixed_new()')
            for j,v in enumerate(values):
                if v: out.append(f'\t{name}[{j}]={v}')
        rows=[f'{name}: {name}.as_slice().take({len(values)})' for name,values in zip(names,args[2:])]
        pool=''.join('\\x%02x'%b for b in args[0])
        rows.insert(1,'arm_count: '+str(args[1]))
        rows.insert(5,'pool: b"'+pool+'"')
        out.append('\treturn web_transaction_guarded_split('+', '.join(rows)+')=='+str(int(expected)))
        yield '\n'.join(out)+'\n'
