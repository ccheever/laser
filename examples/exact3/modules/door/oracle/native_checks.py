"""Small ABI-only boundary cases used in both check.sh and kmutate."""
import ctypes as c
from pathlib import Path
import re, struct

class Slice(c.Structure):
    _fields_ = [('data', c.c_void_p), ('length', c.c_uint32)]

def loan(b, n=None):
    return Slice(c.cast(b, c.c_void_p), len(b) if n is None else n)

def bridge(lib, prefix):
    def row(tag, *parts):
        data = bytes([tag])+b''.join(parts)
        return struct.pack('<I', len(data))+data
    def number(n):
        return row(2, struct.pack('<Q', n))
    def check(name, data, expected, size=256):
        out = c.c_uint32() if name=='debug' else c.c_int64()
        dst = c.create_string_buffer(size)
        f = getattr(lib, prefix+'door_'+name)
        assert f(loan(data), loan(dst), c.byref(out))==0
        actual = dst.raw[:out.value] if 0<=out.value<=size else out.value
        assert actual==expected, (name,actual,expected)
    check('debug', b'\xff', 0xffffffff)
    check('debug', b'a\n', b'"a\\n"', 5)
    check('debug', b'a\n', 0xffffffff, 4)
    check('diagnostics', b'', -2)
    check('diagnostics', row(6), b'')
    item = row(7, *(row(1,bytes([ch])) for ch in b'abcd'))
    text = b'[a] b: c (fix: d)'
    check('diagnostics', row(6,item,item), text+b'; '+text)
    check('diagnostics', row(6,item,item), -1, len(text))
    check('diagnostics', row(6,item), -1, len(text)-1)
    check('error_debug', b'', -2)
    check('error_debug', row(7), -2)
    # Missing siblings in structurally valid but mistyped loans.
    check('error_debug', row(7,row(1,b'a'*23)), -2)
    check('error_debug', row(7,number(3),row(1,b'a'*10)), -2)
    check('error_debug', row(7,number(3),row(1,b'abc'),row(1,b'def')), -2)
    # Tag 3 only consumes its first string. Null in the unused last
    # position makes the minimum length of 33 exactly reachable.
    check('error_debug', row(7,number(3),row(1),row(1),row(0)), b'GrantDenied { capability: "" }')
    for tag in [0,15]:
        check('error_debug', row(7,number(tag),row(1),row(1),number(0)), -2)
    for line in Path('oracle/trace.tsv').read_bytes().splitlines():
        tag, expected = line.split(b'\t')
        data = row(7,number(int(tag)),row(1,b'a'),row(1,b'b'),number(2**64-1))
        check('error_debug', data, expected, len(expected))
        check('error_debug', data, -1, len(expected)-1)

def owner(lib, code):
    prefix = re.search(r'(laser_host__ko9_DoorStore_\w+_)size\(',code)[1]
    def method(name, typ=c.c_uint32):
        f=getattr(lib, prefix+name)
        f.restype=typ
        return f
    state=c.create_string_buffer(method('size', c.c_size_t)(2))
    method('begin',None)(state,2)
    for i in [0,1]:
        assert method('create')(state,i)==0
    add,read,load,name,save,spelling,step,temporary=[method('method'+str(i),c.c_uint64 if i in (0,1,2,5) else c.c_uint32) for i in range(8)]
    def call(slot,op,*args):
        data=(c.c_uint64*12)(*args)
        result=c.c_uint64()
        assert step(state,slot,op,loan(data),c.byref(result))==0
        return result.value
    first=c.c_uint64()
    second=c.c_uint64()
    assert name(state,0,loan(b'abc'),c.byref(first))==0 and first.value==1
    assert save(state,0,loan(b'\xff\0bc'),c.byref(second))==0 and second.value==0
    assert call(0,80,1,2,3,4)==1
    assert call(0,129,9,8,7,6)==0
    assert call(0,120,1,2)==2
    assert call(0,121,3,4)==3
    assert call(0,127,99)==4
    assert call(0,122,1,2,3,0)==0 and call(0,1,87)==0
    assert call(0,122,1,2,3,1)==0 and call(0,1,87)==1
    for n,args in enumerate([(1,2,3),(2,2,3),(1,3,3),(1,2,4)],1):
        assert call(0,122,*args,1)==0
        assert call(0,1,87)==n
    assert call(0,1,87)==4
    assert call(0,128,55,0)==9 and call(0,128,55,0)==0
    assert call(0,6,6,7)==10 and call(0,6,6,7)==10
    assert call(0,126)==2**64-1
    for part,size in enumerate([11,7,8]):
        for i in range(size+1):
            words=(c.c_uint64*9)()
            n=read(state,0,part,i,loan(words))
            assert n==(0 if i==size else (9 if part==0 else 1)), (part,i,n)
            if n:
                assert add(state,1,part,loan(words,n))==1
    for slot in [0,1]:
        assert [call(slot,0,1,i) for i in range(9)]==[9,8,7,6,0,0,0,0,80]
        assert call(slot,5,121,0,1)==4
        assert call(slot,3,120,1,2)==2 and call(slot,4,127,99)==4
        for f,token,expected in [(spelling,first,b'abc'),(load,second,b'\xff\0bc')]:
            dst=c.create_string_buffer(len(expected))
            assert f(state,slot,token,loan(dst,len(expected)-1))==len(expected)
            assert dst.raw==bytes(len(expected))
            assert f(state,slot,token,loan(dst))==len(expected)
            assert dst.raw==expected
    method('clear',None)(state)
    method('begin',None)(state,2)
    for i in [0,1]:
        assert method('create')(state,i)==0
    def put(f,data):
        n=c.c_uint64()
        assert f(state,0,loan(data),c.byref(n))==0
        return n.value
    def verify(f,id,data,slot=0):
        dst=c.create_string_buffer(len(data))
        assert f(state,slot,c.c_uint64(id),loan(dst))==len(data)
        assert dst.raw==data
    def step0(op,*args):
        return call(0,op,*args)
    assert step0(130)==0
    assert step0(80,1,1)==1 and step0(131)==2
    assert put(name,b'known')==put(temporary,b'known')==1
    assert put(temporary,b'\xff')==0
    assert put(temporary,b'junk')==2**32
    step0(73,0,0,5,2**32)
    for req in [3,4]:
        root=step0(73,0,0,7)
        child=step0(73,root,put(temporary,bytes([req])),6)
        step0(73,child,0,5,put(temporary,b'body'+bytes([req])))
        ctx=step0(93,20+req)
        step0(92,req,0,root,req,ctx)
    step0(96,2,7,9,10,11,0,13,14)
    step0(114,8)
    for req in [8,9]:
        step0(116,req,0,0,0,0,0,0,0,58)
    for tag in [6,50,62,74,87,100,123]:
        step0(116,11,0,0,0,0,0,0,0,tag)
    assert step0(130,12)==1 and step0(132)==1
    assert [step0(138,0,c) for c in range(8)]==[2,7,9,10,11,12,13,14]
    assert step0(138,1,1)==step0(138,2**32,1)==0
    assert step0(137,92,4)==2 and step0(0,0,0)==12
    assert step0(137,92,9)==0
    assert [step0(133,i) for i in range(4)]==[13,28,9,0]
    assert step0(7,73,3,3)==4 and step0(7,73,4,3)==0 and step0(7,73,13)==0
    assert step0(7,73,4,8)==0 and step0(7,73,2**64-1)==0
    assert step0(113,3)==0 and step0(130)==1
    assert step0(138,1,0)==3 and step0(137,92,4)==1 and step0(0,0,0)==7
    assert step0(132)==2 and step0(133)==8 and step0(133,1)==14
    assert step0(0,7,2)==3 and step0(0,7,4)==6 and step0(0,6,0)==24
    assert step0(0,5,0)==4 and step0(7,73,4,4)==5
    verify(spelling,step0(0,4,1),b'\x04')
    verify(spelling,step0(0,5,3),b'body\x04')
    for req,code in [(3,1),(8,1),(9,2)]:
        step0(116,req,0,0,0,0,0,0,0,58)
        assert step0(113,req)==code
    assert step0(108)==1 and step0(130)==1 and step0(133,1)==0
    assert put(save,b'garbage')==0
    support=step0(127,put(save,b'T'))
    pred=step0(112,1,2,3,4,put(save,b'PD'))
    for data in [b'old',b'new']:
        step0(104,1,put(save,data)+1)
    assert step0(135)==1 and step0(133,3)==18
    assert step0(0,support,1)==0 and step0(0,pred,1)==2
    verify(load,step0(0,support,0),b'T')
    verify(load,step0(0,pred,4),b'PD')
    verify(load,step0(0,step0(104,1),1)-1,b'new')
    assert step0(134)==0 and step0(133)==step0(133,2)==0
    assert step0(136)==1
    for data in [b'old',b'one',b'two']:
        step0(47,1,2,step0(73,0,0,5,put(temporary,data)))
        if data==b'one':
            step0(48)
        assert step0(136)==1
    assert step0(133)==4 and step0(133,1)==14
    p=step0(49,1,2)
    verify(spelling,step0(0,p,3),b'one')
    step0(48)
    assert step0(136)==1 and step0(133)==3 and step0(133,1)==7
    token=step0(0,step0(49,1,2),3)
    verify(spelling,token,b'two')
    words=(c.c_uint64*9)()
    for i in range(8):
        n=read(state,0,3,i,loan(words))
        assert n==(1 if i<7 else 0)
        if n: assert add(state,1,3,loan(words,n))==1
    verify(spelling,token,b'two',1)
    method('clear',None)(state)
    upload=method('method8',c.c_uint64)
    def catalog(parts):
        return b''.join(f'{len(x):08x}'.encode()+x for x in parts)
    def install(data,ok):
        method('begin',None)(state,2)
        assert method('create')(state,0)==0 and step0(80)==1
        assert upload(state,0,loan(data))==int(ok),data
        assert step0(1,127)==int(ok)
        if not ok: method('clear',None)(state)
    def packet(tag,*children):
        data=bytes([tag])+b''.join(children)
        return struct.pack('<I',len(data))+data
    def number(tag,value): return packet(tag,struct.pack('<Q',value))
    def string(value): return packet(1,value)
    row=[b'p',b'v',b'core',b'6',b'1',b'why',b'1',b'13',b'1',b'cpu',b'2',b'arm',b'x86',b'0',b'2',b'1234']
    data=catalog(row)
    for i in range(1,len(data)): install(data[:i],False)
    for i,bad in [(0,b'\xff'),(3,b'7'),(3,b'/'),(3,b':'),(3,b''),(3,b'4294967295'),
                  (3,b'10000000000'),(4,b'2'),(6,b'2'),(8,b'2'),(10,b'42'),(14,b'3')]:
        install(catalog(row[:i]+[bad]+row[i+1:]),False)
    for offset in [0,4]:
        install(data[:offset]+b'x'+data[offset+1:],False)
    install(b'',True)
    verify(load,0,packet(6))
    method('clear',None)(state)
    alt=[b'p',b'v',b'',b'0',b'0',b'yes',b'0',b'0',b'0',b'']
    install(data+catalog(alt),True)
    assert step0(1,83)==2 and step0(1,127)==1
    assert step0(133,2)==sum(len(t)+4 for t in {b"p",b"v",b"core",b"why",b"",b"yes"})
    for i,parts in enumerate([row,alt]):
        p=step0(2,83,i)
        for col in [0,1,2,5]:
            verify(spelling,step0(0,p,col),parts[col])
        assert step0(0,p,3)==int(parts[3]) and step0(0,p,4)==i
    def record(parts,os,preds):
        return packet(33,*map(string,parts[:3]),number(101,int(parts[3])),
                      packet(55,number(2,int(parts[4])),string(parts[5])),os,preds,
                      number(108,int(parts[-2])),string(parts[-1]))
    pred=packet(22,string(b'cpu'),packet(6,string(b'arm'),string(b'x86')))
    verify(load,0,packet(6,record(row,string(b'13'),packet(6,pred)),record(alt,packet(0),packet(6))))
    method('clear',None)(state)
    # Deliberately interleave tags. K emits independent tables in
    # dependency order, preserving insertion order inside a table.
    method('begin',None)(state,2)
    for i in [0,1]:
        assert method('create')(state,i)==0
    send=method('method10',c.c_uint64)
    buf=(c.c_uint64*12)()
    assert send(state,0,False,0,loan(buf))==0
    key=call(0,6,101,102)
    assert key==1 and call(1,6,21,22)==1
    assert step0(50,key,2)==0 and step0(53,key,98)==0
    def insert(tag,*fields):
        return step0(116,*fields,*([0]*(8-len(fields))),tag)
    assert insert(58,70)==4
    parent=insert(54,80,40,50,103,1,2,3,4)
    assert parent==5
    assert insert(52,key,4,80)==6
    assert step0(116,80,key,0,0,0,0,0,0,56,54)==7
    assert step0(116,80,104,0,0,0,0,0,0,57,54)==8
    assert insert(55,81,41,51,105)==9
    assert insert(53,5,7)==10 and insert(58,72)==11
    assert send(state,0,True,12,loan(buf))==0
    for leases,order in [(False,[2,3]),(True,[6,10,5,9,7,8,4,11])]:
        cursor=0
        for expected in order:
            cursor=send(state,0,leases,cursor,loan(buf))
            assert cursor==expected,(cursor,expected)
            tag=step0(0,cursor,8)
            original=[step0(0,cursor,i) for i in range(9)]
            if tag in (56,57): original[0]=80
            assert list(buf[:9])==original
            assert buf[9]==(54 if tag in (56,57) else 0)
            assert list(buf[10:])=={50:[101,102],51:[101,102],52:[101,102],54:[103,0],
                                   55:[105,0],56:[101,102],57:[104,0]}.get(tag,[0,0])
            for i in [10,11]:
                if buf[i]: buf[i]+=1000
            result=call(1,139,*buf)
            if tag in (50,51): assert result==0
            else: assert result!=0
        assert send(state,0,leases,cursor,loan(buf))==0
    key2=call(1,3,6,1101,1102)
    assert key2==2 and call(1,1,6)==2
    assert call(1,51,key2)==2 and call(1,3,51,key2,98)!=0
    resource=call(1,4,52,key2)
    assert resource!=0 and call(1,0,resource,1)==4
    active=call(1,4,54,80)
    assert active!=parent and call(1,0,active,3)==1103
    assert call(1,5,55,0,3)==1105 and call(1,5,53,0,1)==7
    assert call(1,3,57,active,1104)!=0
    edge=call(1,3,56,active,key2)
    assert edge!=0 and call(1,0,edge,2)==resource
    assert call(1,5,58,1,0)==72
    method('clear',None)(state)
    method('begin',None)(state,2)
    assert method('create')(state,0)==0
    released=method('method11',c.c_uint64)
    assert step0(16)==1 and step0(16)==2 and step0(17)==2
    assert step0(10)==3 and step0(13,3)==1 and step0(14,0)==1
    assert released(state,0,0,loan(buf,2))==2 and list(buf[:2])==[3,2]
    assert released(state,0,1,loan(buf,1))==1 and buf[0]==2
    assert released(state,0,2,loan(buf,0))==0
    method('clear',None)(state)
    method('begin',None)(state,2)
    assert method('create')(state,0)==0
    status=c.c_uint64()
    assert step(state,0,1,loan(buf,11),c.byref(status))==0
    assert status.value==2**64-1
    assert step0(50,5,2)==0 and step0(53,5,6)==0
    assert step0(1,50)==step0(1,51)==1
    assert step0(57)==0 and step0(1,50)==step0(1,51)==0
    assert step0(131)!=0
    refused=insert(96,2,42,3,4,5,64)
    assert step0(0,refused,5)==64
    assert step0(130)==1 and step0(138,0,5)==64
    refused=insert(96,2,43,3,4,5,65)
    assert step0(130,123)==1 and step0(138,1,5)==123
    method('clear',None)(state)
    method('begin',None)(state,2)
    assert method('create')(state,0)==0
    validation=method('method9')
    path='pñg.a'.encode()
    key=put(temporary,path)
    assert step0(75,0,0,key)==4
    size=c.c_uint64()
    data=c.create_string_buffer(len(path))
    for n in (0,len(path)-1,len(path)):
        assert validation(state,0,4,loan(data,n),c.byref(size))==0
        assert size.value==len(path)
        assert data.raw==(path if n==len(path) else bytes(len(path)))
    method('clear',None)(state)
