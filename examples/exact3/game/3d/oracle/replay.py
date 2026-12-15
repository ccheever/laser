"""Generate field access and test batches from the single frozen record layout."""
import re
from pathlib import Path

def generate(oracle,counts,literal):
    schema=Path('types.lsrk').read_text()
    code=[]
    for name in ['Material','Override','Sun','Fill','Environment','Solid','Shadows','Fog']:
        fields=re.findall(r'\t(\w+): u32',schema.split('record G3'+name+':\n')[1].split('\n\n')[0])
        if name in ('Material','Override','Sun','Environment'):
            args=', '.join(f'{f}: row.read_u32_le({4*i})' for i,f in enumerate(fields))
            code.extend([f'fn g3_read_{name}(row: Slice[u8]) -> G3{name}:',f'\treturn G3{name}({args})'])
        code.append(f'fn g3_same_{name}(v: G3{name}, row: Slice[u8]) -> bool:')
        code.extend(f'\tif v.{f}!=row.read_u32_le({4*i}): return false' for i,f in enumerate(fields))
        code.append('\treturn true')
    for name,size in [('defaults',568),('finish',72),('light',100),('surface',400),('wire',192),('metadata',48)]:
        data=bytes.fromhex((oracle/(name+'.hex')).read_text())
        assert len(data)%size==0 and len(data)>0
        counts[name]=len(data)//size
        table='G3_'+name.upper()+'_CASES'
        code.append(literal(table,data))
        if name in ('light','surface','wire'):
            for start in range(0,counts[name],48):
                end=min(start+48,counts[name])
                code.extend(['@export_abi', f'pub fn test_g3_{name}_{start}() -> bool:',
                    '\tfacets fuel', f'\tlet data={table}', f'\tfor i in {start}..<{end}:',
                    f'\t\tif not g3_test_{name}(data.tail(i*{size})): return false','\treturn true'])
    return '\n'.join(code)+'\n'+(oracle/'values.lsrk').read_text()
