"""Apply the stock Rust change observations to K equality and storage."""
from pathlib import Path
def tests():
    rows=Path('oracle/geometry.txt').read_text().splitlines()
    code=[]
    for i,line in enumerate(rows):
        axis,a,b,expected=map(int,line.split())
        if i%8==0:
            code+=['','@export_abi',f'fn test_ce_publish_bits_{i//8}() -> bool:',
                   '\tvar a: FixedArray[u64,9]=fixed_new()',
                   '\tvar b: FixedArray[u64,9]=fixed_new()',
                   '\tvar ids: FixedArray[u32,1]=fixed_new()',
                   '\tvar q: CePublishQueue=CePublishQueue()',
                   '\tvar meta: FixedArray[u64,19]=fixed_new()',
                   '\tvar words: FixedArray[u64,18]=fixed_new()',
                   '\tmeta[8]=1','\tmeta[10]=4294967297',
                   '\ta[0]=4294967297','\tb[0]=4294967297']
        code.extend([f'\ta[{3+axis}]={a}',f'\tb[{3+axis}]={b}'])
        neg='not ' if expected==2**64-1 else ''
        code.append('\tif '+neg+'ce_publish_node_equal(old:a.as_slice(),fresh:b.as_slice(),previous:ids.as_slice(),current:ids.as_slice()): return false')
        if not neg:
            code+= [f'\tmeta[{13+axis}]={b}',
                    '\tif not q.retain(meta:meta.as_slice(),children:ids.as_slice(),text:b""): return false',
                    '\tif not q.read(i:0,edit dst:words.as_mut_slice()): return false',
                    f'\tif words[{13+axis}]!={expected} or q.discard()!=1: return false']
        if i%8==7: code.append('\treturn true')
    assert rows and len(rows)%8==0
    return '\n'.join(code)+'\n'
