"""Small typed projections for boundaries and cases such as repeated spans."""
from pathlib import Path
import struct


def row(tag,name='',*children,span=1):
    def encode(pos):
        data=name.encode() if isinstance(name,str) else name
        end=pos+13+len(data)
        body=data
        for child in children:
            sub=child(end)
            end+=len(sub)
            body+=sub
        return struct.pack('<IIBI',end,span,tag,len(data))+body
    return encode


def guards(module,lit):
    extra=Path('oracle/guard_'+module+'.lsrk')
    tests=extra.read_text() if extra.exists() else ''
    if module=='orientationlock':
        attr=row(2,'orientationlock',row(9,'landscape'))
        view=row(1,'column',attr)
        boxed=row(1,'dialog',attr)
        computed=row(1,'column',row(2,'orientationlock',row(10,'landscape')))
        tests+='''
pub fn test_cli_profiles_orientation_limits() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,2048]=fixed_new()
'''
        def call(s,word=b'portrait'):
            return f'cli_check_manifest(s: {lit(s)}, allowed: {lit(word)}, edit dst: dst.as_mut_slice())'
        for s,word,n in [(b'',b'\xff',-2),(b'\xff',b'',-2),(computed(0),b'portrait',0),
                          (row(4,'Card',attr)(0),b'portrait',0),
                          (row(1,'dialog',row(1,'orientationlock'))(0),b'portrait',0)]:
            tests+=f'\tif {call(s,word)}!={n}: return false\n'
        for idx,item in enumerate([view,boxed]):
            single=call(row(8,'Root',item)(0))
            double=call(row(8,'Root',item,item)(0))
            tests+=f'\tlet len{idx}={single}\n\tif len{idx}<=0 or {double}!=len{idx}*2: return false\n'
        tests+='\treturn true\n'
    return tests
