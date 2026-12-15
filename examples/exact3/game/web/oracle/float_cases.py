"""Named vectors also exercise the portable Debug writer in all three arms."""
import json,re
from pathlib import Path

def source(digest=False):
    sections=['fields','number']
    if digest: sections.append('digest')
    fmt='\n'.join(Path(f'vendor/base/{f}.lsrk').read_text() for f in sections)
    fmt=re.sub('^from .*','',fmt,flags=re.M)
    fmt=re.sub('^(  )+',lambda m:'\t'*(len(m[0])//2),fmt,flags=re.M)
    return fmt+'\n'+Path('oracle/format.lsrk').read_text()

def cases(sample=False):
    fixture=json.loads(Path('oracle/float-fixture.json').read_text())
    out=[]
    for group,single in (('named_f32','true'),('named_f64','false')):
        for case in fixture[group]:
            debug,display=case['debug'],case['display']
            bits=case['bits']
            out.append(f'''pub fn test_fmt_{len(out)}() -> bool:
	facets fuel
	var b: FixedArray[u8, 350]=fixed_new()
	if gw_debug(bits: {bits}, single: {single}, edit dst: b.as_mut_slice())!={len(debug)} or not b.as_slice().eq_at(0,b"{debug}"): return false
	return base_display(bits: {bits}, single: {single}, json: false, edit dst: b.as_mut_slice())=={len(display)} and b.as_slice().eq_at(0,b"{display}")
''')
    out.append('''pub fn test_fmt_short() -> bool:
	var b: FixedArray[u8, 349]=fixed_new()
	return gw_debug(bits: 0, single: false, edit dst: b.as_mut_slice())==0
''')
    if sample:
        out=[out[i] for i in (0, 3, 6, 7, 9, 10, 26, 28, 31, 32, 37, 38, 43, 55, 66, 86)]
    return '\n'.join(out)
