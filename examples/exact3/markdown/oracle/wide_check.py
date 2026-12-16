"""Exercise the checked-in wide parsers on both sides of slice boundaries."""
import ctypes as c
import gzip
import os
from pathlib import Path
import struct
import signal
import subprocess
import sys
import tempfile
from widen import joined_wide,variants

class Slice(c.Structure):
    _fields_=[('p',c.c_void_p),('n',c.c_uint)]

def replay(name,lib):
    fn=getattr(c.CDLL(str(lib)),f'laser_{name}_request')
    banks=variants[name]
    u=c.c_uint64
    fn.argtypes=[u,u,u,Slice,Slice,Slice,Slice,u]+[Slice]*banks+[c.POINTER(u)]
    if name=='mx':
        offset=c.CDLL(str(lib)).laser_mp_offset
        offset.argtypes=[u,u,c.POINTER(u)]
        for units,size,answer in [(0,0,0),(2**32-1,2**32,2**32-1),(2**32,2**32,0),
                                  (2**32,2**32+1,2**32),(2**32+1,2**32+2,2**32+1)]:
            out=u(99)
            if offset(units,size,c.byref(out)) or out.value!=answer:
                raise ValueError(('offset',units,size,out.value))
        staged=c.CDLL(str(lib)).laser_mp_request
        staged.argtypes=[u]*9+[Slice]*banks+[c.POINTER(u)]
    def call(op,a,b,mode,src,arg,kinds,faces,expected,width):
        w=(u*(width*banks))()
        ptr=c.addressof(w)
        ret=u(99)
        inputs=[Slice(c.cast(c.c_char_p(x),c.c_void_p),len(x)) for x in (src,arg,kinds,faces)]
        rows=[Slice(ptr+i*width*8,width) for i in range(banks)]
        code=fn(op,a,b,*inputs,mode,*rows,c.byref(ret))
        if code or ret.value or not w[2]<=w[0]<=len(w):
            raise ValueError((op,src[:60],code,ret.value,w[:4],width))
        out=bytes(memoryview(w).cast('B')[8*w[2]:8*w[0]:8])
        if out!=expected:
            raise ValueError((op,src[:100],arg[:60],out[:130],expected[:130]))

        if name=='mx' and op!=0:
            # Same fields and caller's lengths through the staged ABI. A
            # separate adapter probe covers the K stage writer and retries.
            c.memset(ptr,0,c.sizeof(w))
            buf=memoryview(w).cast('B')
            offset=128
            for i,x in enumerate((src,arg,kinds,faces)):
                buf[offset*8:(offset+len(x))*8:8]=x
                offset+=len(x)+(9 if i==0 else 0)
            ret.value=99
            code=staged(op,a,b,len(src),src.count(bytes([10])),len(arg),len(kinds),len(faces),mode,*rows,c.byref(ret))
            if op in (5,6):
                expected=expected.replace(b'4294967295:',b'18446744073709551615:')
            if code or ret.value or not w[2]<=w[0]<=len(w) or bytes(buf[8*w[2]:8*w[0]:8])!=expected:
                raise ValueError(('staged',op,src[:60],arg[:60],code,ret.value,w[:4],width,bytes(buf[8*w[2]:8*w[0]:8])[:140],expected[:140]))
        return w

    # An unmatched underscore records a lower bound in the first frame.
    # Popping the surrounding star pair must clip it back to the empty stack.
    scratch=call(16,0,0,0,b'*a_ b*',b'',b'',b'',b'',8192//banks)
    if scratch[7]!=1 or scratch[scratch[24]+15]!=0:
        raise ValueError('stale delimiter floor')
    call(12,0,0,0,b'',b'',b'[{"name"="ok","prefix":"x"}]',b'',b';',8192//banks)

    # Dropping LF advancement can strand the block cursor indefinitely.
    # A Python exception cannot interrupt a non-returning foreign call.
    signal.alarm(30)
    call(3,0,3,0,b'a\nb',b'',b'',b'',b'a\nb',8192//banks)
    signal.alarm(0)

    # Source occupies the low banks. Output crosses every remaining bank
    # including the final one. A tiny loan must publish a retry minimum.
    n=65536
    call(11,0,0,0,bytes(n),b'',b'',b'',b'"'+b'\\u0000'*n+b'"',(7*n+4096)//banks)
    # Exercise K reads through the final bank too. A heading argument
    # admits leading ASCII zeroes. A missing bank reads NUL and fails.
    width=4096
    arg=b'0'*(width*banks-4096-len(b'heading')-1)+b'1'
    call(17,0,0,0,b'heading',arg,b'',b'',b'6:1:',width)
    first=u()
    ret=u(99)
    empty=Slice()
    code=fn(3,0,1,empty,empty,empty,empty,0,Slice(c.addressof(first),1),*([empty]*(banks-1)),c.byref(ret))
    if code or ret.value!=1 or first.value!=4096: raise ValueError('incorrect retry')
    data=gzip.decompress(Path('oracle/vectors.bin.gz').read_bytes())
    pos=count=0
    while pos<len(data):
        op,a,b,mode,*sizes=struct.unpack_from('<9I',data,pos)
        pos+=36
        args=[]
        for size in sizes:
            args.append(data[pos:pos+size])
            pos+=size
        width=(8192+128*sizes[0]+64*sum(sizes[1:])+banks-1)//banks
        signal.alarm(30)
        call(op,a,b,mode,*args,width)
        signal.alarm(0)
        count+=1
    if pos!=len(data) or not count:raise ValueError('bad corpus')
    print(f'matched {count} committed vectors on {banks} banks, retry and all bank crossings',flush=True)

def check(name,root,build):
    lib=root/f'lib{name}.a'
    if build:
        src=root/f'{name}.lsrk'
        src.write_text(joined_wide(name))
        subprocess.run([os.environ['LASER'],'build',src,'--target=native64','--release','--lean',
                        '--emit-abi',root,'--static-lib',lib],check=True,stdout=subprocess.DEVNULL)
    so=root/f'lib{name}.so'
    flags=['-Wl,-force_load,'+str(lib)] if sys.platform=='darwin' else ['-Wl,--whole-archive',lib,'-Wl,--no-whole-archive']
    subprocess.run(['clang','-shared',*flags,'-o',so],check=True)
    replay(name,so)

if __name__=='__main__':
    if len(sys.argv)==2:
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
            check(sys.argv[1],Path(tmp),True)
    else:
        for name in variants:
            check(name,Path(os.environ['D'])/'k',False)
