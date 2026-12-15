"""Require Rust results before freezing K's private row representation."""
from pathlib import Path
import struct, collections, hashlib
inputs=Path("inputs.bin").read_bytes().split(b'\0')
expected=Path("expected").read_bytes().splitlines()
actual=Path("actual").read_bytes().splitlines()
assert len(inputs)==len(expected)==len(actual),(len(inputs),len(expected),len(actual))
failures=0
for s,a,b in zip(inputs,expected,actual):
    if a==b:continue
    i=next((i for i,(l,r) in enumerate(zip(a,b)) if l!=r),min(len(a),len(b)))
    print(s[:180],i,a[max(0,i-24):i+130],b[max(0,i-24):i+130])
    failures+=1
assert not failures,failures
data=Path("trace.bin").read_bytes()
off=0
cases=collections.defaultdict(list)
while off<len(data):
    op,status,val,t,n,k,a,b=struct.unpack_from('<8I',data,off)
    end=off+32+4*(t+k+a)+n+b
    assert end<=len(data) and t%11==0 and a>=12
    cases[op].append((data[off:end],t,k,a,b))
    off=end
print("Matched sources",len(inputs),"calls",sum(map(len,cases.values())),"operations",{k:len(v) for k,v in cases.items()})
print("maxima", [max(i[j] for rows in cases.values() for i in rows) for j in range(1,5)])
with open('vectors.lsrk','w') as f:
    for op,rows in sorted(cases.items()):
        for j,(case,t,k,a,b) in enumerate(rows):
            name=f'cs_decl_{op}_{j}'
            escaped=''.join('\\x%02x'%i for i in case)
            print(f'pub fn test_{name}() -> bool:',file=f)
            print(f'  let raw=b"{escaped}"',file=f)
            print(f'  var tokens: FixedArray[u32, {t}]=fixed_new()',file=f)
            print(f'  var replies: FixedArray[u32, {max(k,1)}]=fixed_new()',file=f)
            print(f'  var rows: FixedArray[u32, {a+512}]=fixed_new()',file=f)
            print(f'  var dst: FixedArray[u8, {max(b,1)}]=fixed_new()',file=f)
            print('  return cs_decl_replay(raw:, edit tokens: tokens.as_mut_slice(), edit replies: replies.as_mut_slice(), edit rows: rows.as_mut_slice(), edit dst: dst.as_mut_slice())',file=f)
with open("answers.sha256","w") as out:
    for name in ['inputs.bin','expected','trace.bin']:
        print(hashlib.sha256(Path(name).read_bytes()).hexdigest(),name,file=out)
