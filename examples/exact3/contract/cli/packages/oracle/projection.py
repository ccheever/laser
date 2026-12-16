"""Lend the vector's typed input, compare the result in the module store."""
import json,struct

def tape(value):
    words=[]
    strings=bytearray()
    def event(tag,v=0): words.extend([tag,v])
    def text(tag,s):
        raw=s.encode()
        event(tag,len(raw))
        strings.extend(raw)
    def visit(v):
        if isinstance(v,str): text(6,v)
        elif isinstance(v,dict):
            event(3)
            for k,child in v.items():
                text(5,k)
                visit(child)
            event(4)
        elif isinstance(v,list):
            event(1)
            for child in v:visit(child)
            event(2)
        elif v is None:event(7)
        elif isinstance(v,bool):event(8 if v else 12)
        elif isinstance(v,int):event(9 if v>=0 else 10,v%(1<<64))
        else:event(11,int.from_bytes(struct.pack('<d',v),'little'))
    visit(value)
    return words,bytes(strings)

def replay(literal,oracle,work):
    lines=[(oracle/'typed_test.in').read_text()]
    def case(op,data,arg='',status=0,expected=b'',meta=0,raw=None):
        words,strings=tape(data) if raw is None else raw
        assert len(words)<=256
        packed=b''.join(w.to_bytes(8,'little') for w in words)
        if isinstance(expected,str):expected=expected.encode()
        if isinstance(expected,list):
            expected=b''.join(len(t.encode()).to_bytes(4,'little')+t.encode() for t in expected)
        lines.append(f'''
pub fn test_cli_project_{op}_{len(lines)}() -> bool:
	facets fuel
	return cli_project_case(op: {op}, tape: {literal(packed)}, strings: {literal(strings)}, arg: {literal(arg)}, status: {status}, expect: {literal(expected)}, meta: {meta})
''')
    for line in (oracle/'readers.tsv').read_text().split('\n')[:-1]:
        op,src,arg,status,value=json.loads(line)
        if op==6:
            obj=json.loads(src)
            if status and value.startswith("operation"):
                case(17,obj,arg,0,value)
            elif status:case(17,obj,arg,status,value)
            else:
                case(17,obj,arg,0,obj["name"],int(obj["name"].startswith("local/")))
                for item,entry in zip(obj.get("operations",[]),json.loads(value)):
                    case(18,item["slice"],arg,0,entry[2])
            continue
        if op in (2,3):continue
        obj=json.loads(src)
        if op==5:obj,arg=[obj,json.loads(arg)],''
        if op==4:value=json.loads(value)
        case(op,obj,arg,status,value)
    for line in (oracle/'permissions.tsv').read_text().splitlines():
        obj,why=map(json.loads,line.split('\t'))
        case(15,obj,status=int(bool(why)),expected=why)
    for op,src,arg,status,value,meta in map(json.loads,(oracle/'signature.tsv').read_text().split('\n')[:-1]):
        if not status and op in (10,11):value=bytes(value)
        case(op,src,arg,status,value,meta)
    case(18,None,status=-2)
    for tags in [[], ["x"], ["a","a"], ["z","b","a"], ["é","a","a","","b","π","a","é","a"]]:
        case(16,tags,expected=sorted(set(tags)))
    case(16,[None],status=-2)
    case(16,{},status=-2)
    for words,data in [([],b''),([6,1],b''),([6,1],b'\xff'),([6,0],b'x'),([6,1<<32],b''),
                       ([7,0,7,0],b''),([4,0],b''),([3,0,2,0],b''),([3,0,5,0,4,0],b''),
                       ([3,0,6,0,4,0],b''),([1,0,5,0,2,0],b''),([5,0],b''),([1,0],b''),
                       ([0,0],b''),([13,0],b''),([1<<32,0],b''),([3,0,5,0,5,0,4,0],b''),
                       ([11,0x7ff0000000000000],b''),([11,0xfff0000000000000],b''),([11,0x7ff8000000000001],b'')]:
        case(0,None,status=-2,raw=(words,data))
    for op,obj in [(7,None),(1,[]),(5,[{},None]),(9,[1,None,""]),(9,["",False,""]),(9,["",None,0]),(66,"x")]:
        case(op,obj,status=-2)
    (work/'typed_test.lsrk').write_text('\n'.join(lines))
