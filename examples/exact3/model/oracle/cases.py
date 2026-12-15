"""Turn matched inputs and expected bytes into standalone K assertions."""
import json
import os
import pathlib
import re
import sys

scratch = pathlib.Path(os.environ['S'])
source = (scratch/'model.lsrk').read_text()
def literal(s):
    return 'b"' + ''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s.encode()) + '"'

helper = """
fn model_expect(data: Slice[u8], wanted: Slice[u8], mode, press, status: u32, session: u64) -> bool:
    facets no_gc, fuel
    var a: FixedArray[u64, 32768]=fixed_new()
    var b: FixedArray[u8, 16384]=fixed_new()
    let m: MutSlice[u64]=a.as_mut_slice()
    let dst: MutSlice[u8]=b.as_mut_slice()
    let got=model_run(edit m:, data:, edit dst:, mode:, session:, press:)
    if (got>>32)!=as_u64(status) or as_u32(got)!=wanted.len: return false
    for i in 0..<wanted.len:
        if dst[i]!=wanted[i]: return false
    return true
"""
tests=[]
for suite in sys.argv[1:]:
    for i,line in enumerate((scratch/(suite+'.cases')).read_text().splitlines()):
        mode,press,status,rest=line.split(' ',3)
        rest=re.sub(r'\\u\{([0-9a-f]+)\}',lambda m: chr(int(m[1],16)),rest)
        data,n=json.JSONDecoder().raw_decode(rest)
        expected=json.loads(rest[n:].strip())
        tests.append(f"""
pub fn test_model_{suite}_{i}() -> bool:
    facets no_gc, fuel
    return model_expect(data: {literal(data)}, wanted: {literal(expected)}, mode: {mode}, press: {press}, status: {status}, session: 100)
""")
(scratch/'cases.lsrk').write_text(source+(helper+''.join(tests)).replace('    ', '\t'))
