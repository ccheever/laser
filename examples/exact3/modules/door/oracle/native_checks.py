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
    add,read,load,name,save,spelling,step=[method('method'+str(i),c.c_uint64 if i in (0,1,2,5) else c.c_uint32) for i in range(7)]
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
    for part,size in enumerate([11,4,5]):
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
