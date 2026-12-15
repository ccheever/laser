from pathlib import Path
import sys

def literal(h):
    return 'b"' + ''.join('\\x'+h[i:i+2] for i in range(0,len(h),2)) + '"'

def call(op, args):
    if op=='consequence':
        return 'cs_consequence_word(tag: '+args[0]
    if op=='tool':
        return f'cs_tool_derive(tool: {literal(args[0])}, clause: {literal(args[1])}'
    raise ValueError(op)

for i,line in enumerate(Path(sys.argv[1]).read_text().splitlines()):
    op,*args,result=line.split('\t')
    print(f'pub fn test_cs_mem_{op}_{i}() -> bool:')
    size=len(result)//2
    print(f'  var buf: FixedArray[u8, {max(1,size)}]=fixed_new()')
    print(f'  let n={call(op,args)}, edit dst: buf.as_mut_slice())')
    print(f'  return n=={size} and buf.as_slice().eq_at(0, {literal(result)})')
