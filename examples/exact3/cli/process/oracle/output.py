"""Terminal integration effects and byte-for-byte stock pretty JSON."""
from pathlib import Path
import struct
from replay import lit

def pretty(oracle):
    raw=(oracle/'pretty.bin').read_bytes()
    pos=0
    def field():
        nonlocal pos
        n,=struct.unpack_from('<I',raw,pos)
        pos+=4+n
        return raw[pos-n:pos]
    while pos<len(raw):yield field(),field(),field()
    assert pos==len(raw)

def replay(oracle):
    out=[(oracle/'output.lsrk').read_text()]
    for i,(g,extra,want) in enumerate(pretty(oracle)):
        out.append(f"""pub fn test_xcli_pretty_{i}() -> bool:
	facets fuel
	return xp_output(g: {lit(g)},extra: {lit(extra)},want: {lit(want)})""")
    return '\n'.join(out)+'\n'

def mutations(run,body,tests):
    from batch import refuse
    seeds=[
        ('envelope revision','xr_word(g: extra,edit r:)),signed','xr_word(g: extra,edit r:))+1,signed',1),
        ('escaped quotes','if escaped: escaped=false','if escaped: escaped=true',0),
        ('artifact count','bits: bytes','bits: bytes+1',2),
        ('applicability label','code: 8,index: level','code: 8,index: 2',1),
        ('sign extension','bits=bits|0xffffffff00000000','bits=bits|0',6),
        ('input shape','schema: 20','schema: 30',3),
    ]
    results=refuse(run,body,tests,['envelope'],[(a,b,c,'pretty_'+str(i)) for a,b,c,i in seeds],6,'process')
    stream=Path('process/oracle/stream.lsrk').read_text()
    controls=[
        ('retry','reply==5 and writing','reply==5 and not writing',0),
        ('flush','if s[1]==s[2]: s[0]+=2','if s[1]==s[2]: s[0]+=1',0),
        ('diagnostic destination','s[0]=s[5]+4','s[0]=s[5]+3',1),
        ('zero write','s[4]=2','s[4]=1',1),
        ('broken pipe','else if reply==4','else if reply==6',2),
        ('secondary refusal','if s[4]!=0','if s[4]==0',1),
    ]
    results+=refuse(run,body,stream,['stream'],[(a,b,c,'stream_'+str(i)) for a,b,c,i in controls],6,'process')
    return results
