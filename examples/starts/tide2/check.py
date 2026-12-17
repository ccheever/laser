#!/usr/bin/env python3
"""Fail-closed linked-byte correspondence checker; not a semantic proof."""
import sys, struct, pathlib, hashlib
from build import compile_source, Error

def inspect(data):
    def take(off,size):
        if off<0 or size<0 or off+size>len(data): raise Error('truncated Mach-O')
        return data[off:off+size]
    def unpack(fmt,off): return struct.unpack(fmt,take(off,struct.calcsize(fmt)))
    h=unpack('<8I',0)
    if h[0]!=0xfeedfacf or h[1]!=0x100000c or h[3]!=2: raise Error('requires thin Arm64 MH_EXECUTE')
    if h[4]>4096 or h[5]>len(data)-32: raise Error('invalid load commands')
    pos=32; sections=[]; sym=None; executable=[]
    for _ in range(h[4]):
        cmd,size=unpack('<II',pos)
        if size<8 or size%8 or pos+size>32+h[5]: raise Error('invalid load command')
        if cmd==0x19:
            seg=unpack('<II16sQQQQiiII',pos)
            if size!=72+80*seg[9]: raise Error('invalid segment sections')
            if seg[8]&2: pass
            if seg[8]&4: executable.append((seg[3],seg[3]+seg[4],seg[5],seg[6],seg[8]))
            for j in range(seg[9]):
                s=unpack('<16s16sQQIIIIIIII',pos+72+j*80)
                sections.append(s)
        if cmd==2:
            if sym is not None or size!=24: raise Error('ambiguous symtab')
            sym=unpack('<6I',pos)
        pos+=size
    if pos!=32+h[5] or sym is None: raise Error('missing/invalid symbols')
    _,_,off,n,st,sz=sym
    strings=take(st,sz); take(off,n*16)
    found={}
    for i in range(n):
        si,typ,sect,desc,value=unpack('<IBBHQ',off+i*16)
        if si>=len(strings): raise Error('bad symbol string offset')
        end=strings.find(b'\0',si)
        if end<0: raise Error('unterminated symbol')
        try: name=strings[si:end].decode('ascii')
        except UnicodeError: raise Error('non-ASCII symbol table unsupported')
        if typ&0xe0 or typ&0x0e!=0x0e or not typ&1: continue
        if not 1<=sect<=len(sections): raise Error('bad symbol section')
        if name in found: raise Error('duplicate defined symbol '+name)
        found[name]=(value,sections[sect-1])
    return found,executable

def verify(source,path,schedule='left'):
    expected,meta=compile_source(source,schedule)
    data=pathlib.Path(path).read_bytes(); syms,segs=inspect(data)
    translation=None
    ranges=[]
    for f in meta:
        name='_'+f['name']
        if name not in syms: raise Error('missing linked symbol '+name)
        address,s=syms[name]
        if s[0].rstrip(b'\0')!=b'__text' or s[1].rstrip(b'\0')!=b'__TEXT' or not s[8]&0x80000000:
            raise Error('function outside executable text: '+name)
        delta=address-f['offset']
        if translation is None: translation=delta
        if delta!=translation: raise Error('function destinations changed: '+name)
        size=f['size']; within=address-s[2]
        if within<0 or within+size>s[3]: raise Error('function outside section: '+name)
        fileoff=s[4]+within
        if not any(lo<=address and address+size<=hi and (prot&7)==5 and
                   fileoff==fo+address-lo and fileoff+size<=fo+fs
                   for lo,hi,fo,fs,prot in segs):
            raise Error('code mapping is not read/execute or differs from file mapping')
        got=data[fileoff:fileoff+size]
        want=expected[f['offset']:f['offset']+size]
        if got!=want: raise Error('linked instruction bytes differ: '+name)
        ranges.append((fileoff,size,name))
    return {'source_sha256':hashlib.sha256(pathlib.Path(source).read_bytes()).hexdigest(),
            'code_sha256':hashlib.sha256(expected).hexdigest(), 'functions':len(meta),
            'text_bytes':len(expected),'ranges':ranges}

def main():
    if len(sys.argv) not in (3,5) or (len(sys.argv)==5 and sys.argv[3]!='--schedule'):
        raise Error('usage: python3 -B check.py input.src linked-executable [--schedule left|right]')
    r=verify(sys.argv[1],sys.argv[2],sys.argv[4] if len(sys.argv)==5 else 'left')
    print('VERIFIED linked byte correspondence: %d functions, %d bytes' % (r['functions'],r['text_bytes']))
    print('source '+r['source_sha256']); print('code   '+r['code_sha256'])
    print('Trust: compiler translation, checker, host storage promises, linker/loader; no functional proof.')

if __name__=='__main__':
    try: main()
    except (Error,OSError,ValueError,struct.error,RecursionError) as e:
        print('Tide II check refused: '+str(e),file=sys.stderr); sys.exit(1)
