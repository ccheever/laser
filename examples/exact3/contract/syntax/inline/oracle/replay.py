from pathlib import Path
def lit(s):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(s))+'"'
for j,line in enumerate(Path("names.txt").read_text().splitlines()):
    name,arg,answer=line.split(' ')
    func=f'cs_lifted(name: {lit(name)}, n: {arg[1:]}' if arg.startswith('+') else f'cs_hoisted(component: {lit(arg)}, name: {lit(name)}'
    n=len(answer)//2
    print(f'''pub fn test_cs_inline_name_{j}() -> bool:
  var dst: FixedArray[u8, {n+1}]=fixed_new()
  if {func}, edit dst: dst.as_mut_slice().take_mut({n-1}))!=CS_NONE: return false
  for i in 0..<{n+1}:
    if dst[i]!=0: return false
  if {func}, edit dst: dst.as_mut_slice().take_mut({n}))!={n}: return false
  if {func}, edit dst: dst.as_mut_slice())!={n}: return false
  return dst.as_slice().eq_at(0,{lit(answer)}) and dst[{n}]==0''')
