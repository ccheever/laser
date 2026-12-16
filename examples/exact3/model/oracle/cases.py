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
vectors=[]
helpers={}
for suite in sys.argv[1:]:
    start=len(vectors)
    for i,line in enumerate((scratch/(suite+'.cases')).read_text().splitlines()):
        mode,press,status,rest=line.split(' ',3)
        rest=re.sub(r'\\u\{([0-9a-f]+)\}',lambda m: json.dumps(chr(int(m[1],16)))[1:-1],rest)
        data,n=json.JSONDecoder().raw_decode(rest)
        expected=json.loads(rest[n:].strip())
        status,_,session=status.partition(':')
        session=session or '100'
        vectors.append([int(mode),int(press),session,int(status),data,expected])
        # Restore rebuilds session state even when its final durable image is small.
        size=8192 if mode=="8" else 1024
        while size<3*(len(data)+len(expected))+384:
            size*=2
        helper_name=f'model_expect_{size}'
        helpers[size]=helper.replace('16384','DST').replace('32768',str(size)).replace('DST',str(size//2)).replace('model_expect',helper_name)
        if mode=='7' and len(expected)>9000:
            helper_name='model_walk'
        tests.append(f"""
pub fn test_model_{suite}_{i}() -> bool:
    facets no_gc, fuel
    return {helper_name}(data: {literal(data)}, wanted: {literal(expected)}, mode: {mode}, press: {press}, status: {status}, session: {session})
""")
    if suite=='audit':
        (scratch/'audit.json').write_text(json.dumps(vectors[start:],indent=2)+'\n')
(scratch/'vectors.json').write_text(json.dumps(vectors))
source+=pathlib.Path('oracle/stream.lsrk').read_text()
source+=re.sub('(?m)^    ', '\t', ''.join(helpers.values())).replace('\t    if dst', '\t\tif dst')
for shard in range(3):
    group=tests[shard::3]
    text=source+re.sub('(?m)^    ', '\t',''.join(group))
    assert len(set(re.findall(r'^fn (model_expect_\d+)',text,re.M)))==len(helpers)
    (scratch/f'v{shard}.lsrk').write_text(text)
