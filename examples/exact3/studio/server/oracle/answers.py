import re
from pathlib import Path
from requests import literal

def source(rust,function):
    def part(a,b): return rust[rust.index(a):rust.index(b,rust.index(a))]
    body=Path('oracle/answers.rs').read_text()
    body=body.replace('// HEAD',part('let head = format!','// Allow'))
    body=body.replace('// BUSY',part('let body = b"too many','let raw = reply'))
    body=body.replace('// TOKEN',part('let mut hex = String','Ok(hex)'))
    html=part('    fn inject_session_bootstrap','    fn route(')
    return body+'impl Server {\n'+html+'}\n'+function('decode')+function('reason')

def replay(data):
    tests=''
    for i,row in enumerate(data.splitlines()):
        name,*args,expected=row.split('\t')
        tests+=f'\npub fn test_{name}_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst:FixedArray[u8,768]=fixed_new()\n'
        if name=='html':
            call=f'ss_html(page:{literal(args[0])},token:b"fixture",edit dst:dst.as_mut_slice())'
        if name=='decode':
            tests+='\tvar tmp:FixedArray[u8,64]=fixed_new()\n'
            call=f'ss_decode(text:{literal(args[0])},edit tmp:tmp.as_mut_slice(),edit dst:dst.as_mut_slice())'
        if name=='head':
            call=f'ss_head(status:{args[0]},kind:{args[1]},size:10,launches:18446744073709551615,ticks:0,edit dst:dst.as_mut_slice())'
        if name=='busy':
            call='ss_busy(edit dst:dst.as_mut_slice())'
        if name=='token':
            tests+=f'\tif not ss_hex(entropy:{literal(args[0])},edit dst:dst.as_mut_slice()): return false\n'
            call='64'
        if expected=='-': tests+=f'\treturn {call}==SS_BAD\n'
        else: tests+=f'\treturn {call}=={len(expected)//2} and dst.as_slice().eq_at(0,{literal(expected)})\n'
    return tests
