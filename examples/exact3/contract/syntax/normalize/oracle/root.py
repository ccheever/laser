from pathlib import Path
import json
def literal(s):
    return 'b"'+''.join('\\x%02x'%i for i in s.encode())+'"'
for i,line in enumerate(sorted(set(Path('vectors.txt').read_text().splitlines()))):
    pos,app,names=line.split(' ')
    if app=='-' and names!='-':continue
    items=names.split(',') if names!='-' else []
    print(f'''pub fn test_cs_norm_root_{i}() -> bool:
  var work: FixedArray[u64, {100+len(line.encode())*30}]=fixed_new()
  let a=work.as_mut_slice()
  a[0]=1
  let cs=cs_norm_new(edit a:, kind: 1, tag: 0, n: {len(items)})''')
    for j,item in enumerate(items):
        print(f'''  let c{j}=cs_norm_new(edit a:, kind: 39, tag: 0, n: 1)
  cs_norm_set(edit a:, x: c{j}, i: 0, v: cs_norm_text(edit a:, s: {literal(item)}))
  cs_norm_set(edit a:, x: cs, i: {j}, v: c{j})''')
    a='0' if app=='-' else 'cs_norm_text(edit a:, s: '+literal(app)+')'
    print(f'''  let app: u32={a}
  return a[0]!=0 and cs_norm_root(a:, components: cs, name: app)=={pos}''')
