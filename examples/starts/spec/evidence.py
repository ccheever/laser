"""Small, strict little-endian ARM64 Mach-O reader; never loads executable code."""
import struct
from lang import Error
class MachO:
    def __init__(self,path):
        self.data=open(path,'rb').read(); d=self.data
        def unpack(fmt,off):
            size=struct.calcsize(fmt)
            if off<0 or off+size>len(d): raise Error('truncated Mach-O')
            return struct.unpack_from(fmt,d,off)
        magic,cpu,sub,kind,ncmd,sz,flags,res=unpack('<8I',0)
        if magic!=0xfeedfacf or cpu!=0x100000c or kind not in (1,2): raise Error('expected thin ARM64 object or executable')
        if ncmd>1000 or sz>len(d)-32: raise Error('invalid Mach-O command table')
        self.kind=kind; self.sections=[]; self.symbols={}; self.duplicates=set(); self.relocs={}; sym=None; off=32
        for _ in range(ncmd):
            cmd,size=unpack('<II',off)
            if size<8 or off+size>32+sz: raise Error('invalid load command')
            if cmd==0x19:
                if size<72: raise Error('short segment')
                vmaddr,vmsize,segfile,filesize,maxprot,initprot,nsect,segflags=unpack('<QQQQiiII',off+24)
                segname=d[off+8:off+24].rstrip(b'\0').decode()
                if 72+80*nsect>size: raise Error('short sections')
                for j in range(nsect):
                    vals=unpack('<16s16sQQIIIIIIII',off+72+j*80)
                    name,seg,addr,length,fileoff,align,reloc,nrel,fl,r1,r2,r3=vals
                    sec={'name':name.rstrip(b'\0').decode(),'seg':seg.rstrip(b'\0').decode(),'addr':addr,'size':length,'off':fileoff,'reloc':reloc,'nrel':nrel,'flags':fl}
                    sec['prot']=initprot
                    if fileoff+length>len(d): raise Error('section exceeds file')
                    if kind==2 and (sec['seg']!=segname or addr<vmaddr or addr+length>vmaddr+vmsize or fileoff!=segfile+addr-vmaddr or fileoff+length>segfile+filesize):
                        if fl&255 not in (1,12,18): raise Error('section/segment mapping mismatch')
                    self.sections.append(sec)
            if cmd==2:
                if sym: raise Error('duplicate symbol table')
                sym=unpack('<4I',off+8)
            off+=size
        if off!=32+sz or sym is None: raise Error('missing/invalid symbol table')
        symoff,count,stroff,strsize=sym
        if count>1000000 or stroff+strsize>len(d): raise Error('invalid symbols')
        self.names=[]
        for i in range(count):
            ix,typ,sect,desc,val=unpack('<IBBHQ',symoff+16*i)
            if ix>=strsize: raise Error('invalid string offset')
            end=d.find(b'\0',stroff+ix,stroff+strsize)
            if end<0: raise Error('unterminated symbol')
            name=d[stroff+ix:end].decode('utf8'); self.names.append(name)
            if typ&0xe0: continue
            if typ&0x0e==0x0e and sect:
                if sect>len(self.sections): raise Error('bad symbol section')
                if name in self.symbols: self.duplicates.add(name)
                else: self.symbols[name]=(val,self.sections[sect-1])
        for sec in self.sections:
            for i in range(sec['nrel']):
                at,word=unpack('<iI',sec['reloc']+8*i)
                if at<0 or at+4>sec['size']: raise Error('unsupported scattered relocation')
                symbol=word&0xffffff; pcrel=(word>>24)&1; length=(word>>25)&3; ext=(word>>27)&1; typ=word>>28
                if not (ext==1 and pcrel==1 and length==2 and typ==2 and symbol<len(self.names)): raise Error('unsupported relocation')
                key=sec['addr']+at
                if key in self.relocs: raise Error('duplicate relocation')
                self.relocs[key]=self.names[symbol]
    def region(self,start,end):
        if start in self.duplicates or end in self.duplicates: raise Error('ambiguous evidence symbol')
        if start not in self.symbols or end not in self.symbols: raise Error('missing evidence symbol '+start+' or '+end)
        a,s=self.symbols[start]; b,t=self.symbols[end]
        if self.kind==2 and (s['seg']!='__TEXT' or s['name'] not in ('__text','__rill') or s['prot']&7!=5): raise Error('evidence is not in immutable executable text')
        if s is not t or a<s['addr'] or b<a or b>s['addr']+s['size']: raise Error('invalid evidence extent')
        off=s['off']+a-s['addr']; data=self.data[off:off+b-a]
        if len(data)!=b-a: raise Error('truncated code')
        return a,data

def verify(source,path):
    import tempfile,os
    from lang import compile_object
    actual=MachO(path)
    if actual.kind!=2: raise Error('checker requires a linked executable')
    if actual.relocs: raise Error('linked program has unsupported section relocations')
    with tempfile.TemporaryDirectory(prefix='rill-check-') as td:
        p=os.path.join(td,'expected.o'); fs=compile_object(source,p); expected=MachO(p)
        _,identity=expected.region('_rill_identity','_rill_identity_end')
        _,found=actual.region('_rill_identity','_rill_identity_end')
        if identity!=found: raise Error('stale source/compiler identity')
        used=set(); total=0
        for n in fs:
            a,want=expected.region('_'+n,'_rill_end_'+n); b,got=actual.region('_'+n,'_rill_end_'+n)
            if len(want)!=len(got) or len(want)%4: raise Error('code extent mismatch '+n)
            for off in range(0,len(want),4):
                w=struct.unpack_from('<I',want,off)[0]; g=struct.unpack_from('<I',got,off)[0]
                if a+off in expected.relocs:
                    dest=expected.relocs[a+off]; used.add(a+off)
                    if dest not in ('_'+x for x in fs): raise Error('call outside checked unit')
                    if w!=0x94000000 or g&0xfc000000!=0x94000000: raise Error('unsupported call instruction')
                    displacement=g&0x3ffffff
                    if displacement&(1<<25): displacement-=1<<26
                    if b+off+4*displacement!=actual.symbols[dest][0]: raise Error('wrong linked call destination '+n)
                elif w!=g: raise Error('instruction mismatch in %s at +0x%x'%(n,off))
            total+=len(want)
        if used!=set(expected.relocs): raise Error('unconsumed relocations')
    return fs,total
