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
    if tag in ('tokens','blocks'):
        src,dst,marks=args
        n=len(src)//2+1
        print(f'pub fn test_cs_fmt_{tag}_{i}() -> bool:')
        for name,k in [('raw',n*5),('stack',n),('frames',n*8),('marks',len(marks.split(',')))]:
            print(f'  var {name}: FixedArray[u32,{k}]=fixed_new()')
        print(f'  var dst: FixedArray[u8,{len(dst)//2+1}]=fixed_new()')
        fn='tokens' if tag=='tokens' else 'blocks'
        a,b=('raw','frames') if tag=='tokens' else ('lines','braces')
        print(f'  let got=cs_fmt_{fn}(src: {literal(src)}, edit dst: dst.as_mut_slice(), edit marks: marks.as_mut_slice(), edit {a}: raw.as_mut_slice(), edit stack: stack.as_mut_slice(), edit {b}: frames.as_mut_slice())')
        print(f'  if got.status!={len(marks.split(","))//2} or got.value!={len(dst)//2}: return false')
        print(f'  if not cs_matches(data: dst.as_slice(), pos: 0, word: {literal(dst)}): return false')
        for j,v in enumerate(marks.split(',')):print(f'  if marks[{j}]!={v}: return false')
        print('  return true')
