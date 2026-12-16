"""Malformed loan shapes have no Rust source type. Check them separately."""
import json,struct
def word(n):return struct.pack('<I',n)
def packet(fields):
    buf=word(len(fields))
    data=b''
    for x in fields:
        if x is None:buf+=word(1)+word(0)
        elif isinstance(x,int):buf+=word(0)+word(x)
        else:
            x=x.encode()
            buf+=word(4+8*len(fields)+len(data))+word(len(x))
            data+=x
    return buf+data
def invalid():
    entries={1:[[],[None],[0],['a',None]],2:[[],['f',None,1,1,'','',0]],3:[[],['f',1]],
             4:[['a'],['a',0],['a',1],['a',2,'v'],[None,1,'a']],5:[[0],['a','a',None,'a']],
             6:[['x']],7:[[],['f',None,0],['f','q',1],['f','q',0,'p'],
                        ['f','q',0,'p',None,'q','v',0],['f','q',0,'p','h','q','v',1],
                        ['f','q',0,'p','h','q','v',1,'v',1]],
             11:[[],[0]*14,['a']*14,[None]*13,['a']*13+[None,1,'v']],12:[['a']],
             13:[[],[0]],14:[[],[None,'f'],['space.md','f'],['space.md','f']+[9]*15],
             15:[[],[0],[1,0],[1,'a',0],[1,'a',1],[0,1],[0,1,'',1]],
             16:[[],['a','b'],['q','q',1,0],['q','q',0,1],['q','q',0,1,None]],17:[[1],[0]*4],18:[[],[0]*6,[0]*4+[1,0,0],[0]*5+[1,0],[0]*6+[1],['n','v',None,None,0,0,0],['n','v','[]',None,0,0,0,None]],
             19:[[],[1],[0,'x'],[0,'x',1],[0,None,0]],20:[[],[0]*3,[0,1,0,0],[0,0,1,0],[0,0,0,1],[0]*5,['f',0,0,0,'f',5,'name','',0],['f',0,0,0,'f',1,None,'',0]],
             21:[[],[0]*12,[1]*13,[0]*12+[1]],22:[[],['x',1,0],['x',0,1],['x',0,0,0],[None,0,0]],23:[[1],[1,0],[1,None,1],[1,None,1,None,0,0]],24:[['n'],['n',1],['n',1,None,None,None],[None,0]],99:[[],['x',0,0],['f',0]]}
    for op,rows in entries.items():
        for row in rows:yield [op,0,list(packet(row)),-2]
    yield [6,0,list(packet(['p','file','text','x'])[:-1]+b'\xff'),-2]
    yield [23,1,list(packet([])),-2]
    for bad in [b'',b'\0'*3,b'\0'*5,word(1),word(0xffffffff),word(1)+word(10)+word(0),
                word(1)+word(12)+word(1),word(1)+word(12)+word(1)+b'\xff',
                word(1)+word(1)+word(1)]:
        yield [1,0,list(bad),-2]
def refusals():
    return [json.dumps(r,separators=(',',':')) for r in invalid()]
