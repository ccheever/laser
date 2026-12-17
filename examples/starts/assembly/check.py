#!/usr/bin/env python3
"""Compare every emitted function byte in a linked thin Arm64 Mach-O.
Only supported text relocations are direct ARM64_RELOC_BRANCH26 calls.
This is translation identity evidence, not an independent semantic proof.
"""
import pathlib
import struct
import sys
import tempfile
from build import build
from compiler import Error, need

class Mach:
    def __init__(self, path, executable=False):
        self.data = pathlib.Path(path).read_bytes(); d = self.data
        need(len(d)>=32,'truncated Mach-O')
        magic,cpu,sub,filetype,ncmd,sizecmd,flags,reserved = struct.unpack_from('<8I',d)
        need(magic==0xfeedfacf and cpu==0x100000c and sub&0xffffff==0,'only thin little-endian plain Arm64 Mach-O is supported')
        need(filetype==(2 if executable else 1),'expected executable' if executable else 'expected relocatable object')
        need(32+sizecmd<=len(d),'truncated load commands')
        self.sections = {}; self.symbols = {}; self.relocs = []; off = 32; sym = None
        for _ in range(ncmd):
            need(off+8<=32+sizecmd,'invalid load command')
            cmd,size = struct.unpack_from('<II',d,off)
            need(size>=8 and off+size<=32+sizecmd,'bad load command size')
            if cmd == 0x19:
                need(size>=72,'bad segment')
                nsec = struct.unpack_from('<I',d,off+64)[0]
                need(72+80*nsec<=size,'bad section count')
                for i in range(nsec):
                    vals = struct.unpack_from('<16s16sQQ8I',d,off+72+80*i)
                    sect,seg,addr,length,fo,align,ro,nr,fl,_,_,_ = vals
                    name=(seg.rstrip(b'\0'),sect.rstrip(b'\0'))
                    if name==(b'__TEXT',b'__text'):
                        need(name not in self.sections,'duplicate text section')
                        need(fo+length<=len(d) and ro+nr*8<=len(d),'text outside file')
                        self.sections[name]=(addr,length,fo)
                        self.text_reloc = (ro,nr)
            elif cmd == 2:
                need(size==24 and sym is None,'invalid/duplicate symtab')
                sym = struct.unpack_from('<4I',d,off+8)
            off += size
        need(off==32+sizecmd,'inconsistent load commands')
        need((b'__TEXT',b'__text') in self.sections and sym is not None,'missing text/symbol table; use an unstripped executable')
        # Find the __text section's global ordinal for symbol validation.
        off=32; ordinal=0; textord=None
        for _ in range(ncmd):
            cmd,size=struct.unpack_from('<II',d,off)
            if cmd==0x19:
                ns=struct.unpack_from('<I',d,off+64)[0]
                for i in range(ns):
                    ordinal+=1
                    sn,sg=struct.unpack_from('<16s16s',d,off+72+80*i)
                    if sn.rstrip(b'\0')==b'__text' and sg.rstrip(b'\0')==b'__TEXT': textord=ordinal
            off+=size
        so,ns,stro,strsize=sym
        need(so+16*ns<=len(d) and stro+strsize<=len(d),'symbol table outside file')
        self.byindex=[]
        for i in range(ns):
            si,ty,sec,desc,value=struct.unpack_from('<IBBHQ',d,so+16*i)
            need(si<strsize,'bad symbol string index')
            end=d.find(b'\0',stro+si,stro+strsize); need(end>=0,'unterminated symbol')
            name=d[stro+si:end].decode('ascii')
            self.byindex.append(name)
            if (ty&0xe)==0xe and not ty&0xe0 and sec==textord:
                need(name not in self.symbols,'duplicate text symbol '+name); self.symbols[name]=value
        self.addr,self.length,self.fo=self.sections[(b'__TEXT',b'__text')]
        ro,nr=self.text_reloc
        for i in range(nr):
            address,packed=struct.unpack_from('<iI',d,ro+8*i)
            need(address>=0,'scattered relocations unsupported')
            symnum=packed&0xffffff; pcrel=(packed>>24)&1; length=(packed>>25)&3; ext=(packed>>27)&1; ty=packed>>28
            need(ty==2 and pcrel==1 and length==2 and ext==1 and symnum<len(self.byindex),'unsupported relocation')
            self.relocs.append((address,self.byindex[symnum]))
    def bytes(self,start,end):
        need(self.addr<=start<=end<=self.addr+self.length,'symbol outside text')
        return self.data[self.fo+start-self.addr:self.fo+end-self.addr]

def check(source,linked):
    with tempfile.TemporaryDirectory(prefix='loom-check-',dir='/private/tmp') as d:
        obj=pathlib.Path(d)/'expected.o'; p=build(source,obj)
        expected=Mach(obj); actual=Mach(linked,True)
        need(not actual.relocs,'linked text relocations unsupported')
        count=0
        for name in p.fs:
            start='_'+name; end='_loom_end_'+name
            need(start in actual.symbols and end in actual.symbols,'missing linked range '+name)
            a,b=expected.symbols[start],expected.symbols[end]
            x,y=actual.symbols[start],actual.symbols[end]
            need(b-a==y-x and b>a,'function size mismatch '+name)
            buf=bytearray(expected.bytes(a,b))
            for off,target in expected.relocs:
                if a<=off<b:
                    need(target in actual.symbols,'missing call destination '+target)
                    word=struct.unpack_from('<I',buf,off-a)[0]
                    need(word&0xfc000000==0x94000000,'relocation does not name BL')
                    delta=actual.symbols[target]-(x+off-a)
                    need(delta%4==0 and -(1<<27)<=delta<(1<<27),'call out of direct branch range')
                    struct.pack_into('<I',buf,off-a,0x94000000|((delta//4)&0x3ffffff))
            got=actual.bytes(x,y)
            if buf!=got:
                idx=next(i for i,(v,w) in enumerate(zip(buf,got)) if v!=w)
                raise Error(f'{name}: linked instruction bytes differ at +0x{idx & ~3:x}; stale source, wrong destination, or altered code')
            count+=len(buf)
        print(f'checked {len(p.fs)} function ranges, {count} linked instruction bytes; exact source translation and call destinations match')

if __name__=='__main__':
    try:
        need(len(sys.argv)==3,'usage: python3 -B check.py source.src /absolute/linked-executable')
        check(sys.argv[1],sys.argv[2])
    except (Error,OSError,UnicodeError,ValueError,struct.error,RecursionError) as e:
        print('check: '+str(e),file=sys.stderr); sys.exit(1)
