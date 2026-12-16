from pathlib import Path
def literal(s):
    return 'b"'+''.join('\\x'+s[i:i+2] for i in range(0,len(s),2))+'"'
def array(name,data):
    vs=data.split(',')
    print(f'  var {name}: FixedArray[u32,{len(vs)}]=fixed_new()')
    for i,v in enumerate(vs):print(f'  {name}[{i}]={v}')
for i,line in enumerate(Path("vectors.tsv").read_text().splitlines()):
    tag,*args=line.split('\t')
    if tag=='project':
        src,dst,marks,before,after=args
        print(f'pub fn test_cs_fmt_origin_{i}() -> bool:')
        array('marks',marks)
        array('spans',before)
        print(f'  if not cs_fmt_restore(src: {literal(src)}, dst: {literal(dst)}, marks: marks.as_slice(), n: {len(marks.split(","))//2}, edit spans: spans.as_mut_slice()): return false')
        print('  return '+' and '.join(f'spans[{j}]=={v}' for j,v in enumerate(after.split(','))))
